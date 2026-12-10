//! PORT32 pins proving DaveDogg plan-review hardening obligations:
//! fake-slow-python timeout, SIGINT (130), SIGKILL + Linux PR_SET_PDEATHSIG +
//! stale-scratch startup sweep, per-file `budget_exhausted` reason and `--check`
//! partial semantics, resolved merge-base `base_sha` and fail-safe import fallback,
//! single/multiple/space `--pytest-arg` values, and all documented exit codes.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
#[cfg(unix)]
use std::time::{Duration, Instant};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn scratch(slug: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let path = std::env::temp_dir().join(format!(
        "ostensible-port32-{}-{n}-{slug}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).expect("scratch dir creates");
    path
}

fn write(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("parent dir creates");
    }
    fs::write(path, content).expect("fixture file writes");
}

fn door(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ostensible"))
        .env_remove("VIRTUAL_ENV")
        .args(args)
        .output()
        .expect("ostensible runs")
}

#[cfg(unix)]
extern "C" {
    fn kill(pid: i32, sig: i32) -> i32;
}

#[cfg(unix)]
fn process_alive(pid: i32) -> bool {
    // SAFETY: signal 0 probes process existence without delivering a signal.
    unsafe { kill(pid, 0) == 0 }
}

#[cfg(unix)]
fn wait_for_pids(path: &Path, expected: usize) -> Vec<i32> {
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        if let Ok(raw) = fs::read_to_string(path) {
            let trimmed = raw.trim();
            if !trimmed.is_empty() {
                let parts: Vec<i32> = trimmed
                    .split(',')
                    .filter(|s| !s.is_empty())
                    .filter_map(|s| s.parse::<i32>().ok())
                    .collect();
                if parts.len() == expected {
                    return parts;
                }
            }
        }
        assert!(
            Instant::now() < deadline,
            "timed out waiting for {expected} pid(s) at {}",
            path.display()
        );
        std::thread::sleep(Duration::from_millis(25));
    }
}

#[cfg(unix)]
#[test]
fn test_fake_slow_python_is_killed_at_timeout_and_reported_inconclusive() {
    use std::os::unix::fs::PermissionsExt;

    let root = scratch("fake-slow-py");
    let proj = root.join("proj");
    let sentinel = root.join("sentinel");
    fs::create_dir_all(&sentinel).unwrap();
    let pid_file = sentinel.join("fake.pid");
    let pid_tmp = sentinel.join("fake.pid.tmp");

    write(&proj.join("calc.py"), "def inc(x):\n    return x + 1\n");
    write(
        &proj.join("test_fast.py"),
        "from calc import inc\n\n\ndef test_one():\n    assert inc(1) == 2\n\n\ndef test_two():\n    assert inc(2) == 3\n",
    );

    let fake_py = root.join("fake_python.sh");
    write(
        &fake_py,
        &format!(
            "#!/bin/sh\nif [ \"${{1:-}}\" = \"-c\" ]; then\n  exit 0\nfi\nif [ \"${{1:-}}\" = \"-m\" ] && [ \"${{2:-}}\" = \"pytest\" ]; then\n  printf '%s' \"$$\" > \"{}\"\n  mv -f \"{}\" \"{}\"\n  sleep 60\n  exit 0\nfi\nexit 0\n",
            pid_tmp.display(),
            pid_tmp.display(),
            pid_file.display(),
        ),
    );
    let mut perms = fs::metadata(&fake_py).unwrap().permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&fake_py, perms).unwrap();

    let start = Instant::now();
    let out = door(&[
        "--timeout",
        "1",
        "--python",
        fake_py.to_str().unwrap(),
        "--json",
        proj.to_str().unwrap(),
    ]);
    let elapsed = start.elapsed();

    assert_eq!(out.status.code(), Some(0));
    assert!(
        elapsed < Duration::from_secs(7),
        "fake slow python timeout took too long: {elapsed:?}"
    );
    let json = String::from_utf8(out.stdout).expect("utf8 json");
    assert!(
        json.contains("\"status\": \"inconclusive\""),
        "expected inconclusive verdict: {json}"
    );

    std::thread::sleep(Duration::from_millis(100));
    let pids = wait_for_pids(&pid_file, 1);
    assert!(
        !process_alive(pids[0]),
        "fake slow python pid {} survived --timeout",
        pids[0]
    );
    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn test_sigint_kills_child_process_group_cleans_scratch_and_exits_130() {
    let root = scratch("sigint-130");
    let proj = root.join("proj");
    let sentinel = root.join("sentinel");
    fs::create_dir_all(&sentinel).unwrap();
    let pids_file = sentinel.join("pids.txt");
    let pids_tmp = sentinel.join("pids.txt.tmp");

    write(&proj.join("calc.py"), "def inc(x):\n    return x + 1\n");
    write(
        &proj.join("test_hang.py"),
        &format!(
            "import os, subprocess, sys, time\nfrom calc import inc\n\n\ndef test_hang():\n    gc = subprocess.Popen([sys.executable, '-c', 'import time; time.sleep(60)'])\n    with open(r'{}', 'w') as fh:\n        fh.write(f'{{os.getpid()}},{{gc.pid}}')\n        fh.flush()\n    os.replace(r'{}', r'{}')\n    time.sleep(60)\n    assert inc(1) == 2\n",
            pids_tmp.display().to_string().replace('\\', "\\\\"),
            pids_tmp.display().to_string().replace('\\', "\\\\"),
            pids_file.display().to_string().replace('\\', "\\\\"),
        ),
    );

    let mut child = Command::new(env!("CARGO_BIN_EXE_ostensible"))
        .env_remove("VIRTUAL_ENV")
        .args(["--timeout", "30", proj.to_str().unwrap()])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("ostensible spawns");
    let opid = child.id();

    let pids = wait_for_pids(&pids_file, 2);
    let (pytest_pid, gc_pid) = (pids[0], pids[1]);

    // Send SIGINT (2) and expect 128 + 2 = 130.
    unsafe {
        kill(opid as i32, 2);
    }
    let status = child.wait().expect("ostensible exits after SIGINT");
    assert_eq!(status.code(), Some(130), "SIGINT must exit 130");

    std::thread::sleep(Duration::from_millis(150));
    assert!(!process_alive(pytest_pid), "pytest child survived SIGINT");
    assert!(!process_alive(gc_pid), "grandchild survived SIGINT");

    let tmp_prefix = format!("ostensible-{opid}-");
    let leftovers: Vec<PathBuf> = fs::read_dir(std::env::temp_dir())
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .map(|n| n.to_string_lossy().starts_with(&tmp_prefix))
                .unwrap_or(false)
        })
        .collect();
    assert!(
        leftovers.is_empty(),
        "leftover scratch dirs after SIGINT: {leftovers:?}"
    );
    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn test_sigkill_parent_leaves_folder_swept_by_next_run_and_kills_linux_child() {
    let root = scratch("sigkill-sweep");
    let proj = root.join("proj");
    let quick = root.join("quick");
    let sentinel = root.join("sentinel");
    fs::create_dir_all(&sentinel).unwrap();
    let pids_file = sentinel.join("pids.txt");
    let pids_tmp = sentinel.join("pids.txt.tmp");

    write(&proj.join("calc.py"), "def inc(x):\n    return x + 1\n");
    write(
        &proj.join("test_hang.py"),
        &format!(
            "import os, subprocess, sys, time\nfrom calc import inc\n\n\ndef test_hang():\n    gc = subprocess.Popen([sys.executable, '-c', 'import time; time.sleep(60)'])\n    with open(r'{}', 'w') as fh:\n        fh.write(f'{{os.getpid()}},{{gc.pid}}')\n        fh.flush()\n    os.replace(r'{}', r'{}')\n    time.sleep(60)\n    assert inc(1) == 2\n",
            pids_tmp.display().to_string().replace('\\', "\\\\"),
            pids_tmp.display().to_string().replace('\\', "\\\\"),
            pids_file.display().to_string().replace('\\', "\\\\"),
        ),
    );
    write(&quick.join("q.py"), "def ok():\n    return 1\n");
    write(
        &quick.join("test_q.py"),
        "from q import ok\n\n\ndef test_ok():\n    assert ok() == 1\n",
    );

    let mut child = Command::new(env!("CARGO_BIN_EXE_ostensible"))
        .env_remove("VIRTUAL_ENV")
        .args(["--timeout", "30", proj.to_str().unwrap()])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("ostensible spawns");
    let opid = child.id();

    let pids = wait_for_pids(&pids_file, 2);
    let (pytest_pid, gc_pid) = (pids[0], pids[1]);

    let tmp_prefix = format!("ostensible-{opid}-");
    let has_before = fs::read_dir(std::env::temp_dir())
        .unwrap()
        .flatten()
        .any(|e| e.file_name().to_string_lossy().starts_with(&tmp_prefix));
    assert!(has_before, "expected live scratch dir {tmp_prefix}*");

    // Uncatchable SIGKILL on ostensible parent.
    unsafe {
        kill(opid as i32, 9);
    }
    let _ = child.wait().expect("ostensible reaped after SIGKILL");

    #[cfg(target_os = "linux")]
    {
        let deadline = Instant::now() + Duration::from_secs(3);
        while process_alive(pytest_pid) && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(25));
        }
        assert!(
            !process_alive(pytest_pid),
            "Linux PR_SET_PDEATHSIG must kill pytest child {pytest_pid} when ostensible receives SIGKILL"
        );
    }

    // Reap test children manually on non-Linux hosts (e.g. macOS lacks PR_SET_PDEATHSIG) so nothing leaks.
    unsafe {
        kill(pytest_pid, 9);
        kill(gc_pid, 9);
    }

    // Also create a deterministic dead-pid leftover directory immediately before the next run
    // so parallel test runners cannot race our assertion on startup sweep removal.
    let mut short_child = Command::new("sh")
        .args(["-c", "exit 0"])
        .spawn()
        .expect("short child spawns");
    let dead_pid = short_child.id();
    let _ = short_child.wait();
    let dead_leftover = std::env::temp_dir().join(format!("ostensible-{dead_pid}-0"));
    fs::create_dir_all(&dead_leftover).expect("dead-pid marker dir creates");

    let next_out = door(&["--json", quick.to_str().unwrap()]);
    assert_eq!(next_out.status.code(), Some(0));

    let has_opid_after = fs::read_dir(std::env::temp_dir())
        .unwrap()
        .flatten()
        .any(|e| e.file_name().to_string_lossy().starts_with(&tmp_prefix));
    assert!(
        !has_opid_after,
        "startup sweep must remove SIGKILL-leftover {tmp_prefix}* dir"
    );
    assert!(
        !dead_leftover.exists(),
        "startup sweep must remove dead-pid dir {}",
        dead_leftover.display()
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn test_budget_exhausted_sets_per_file_reason_and_check_partial_semantics() {
    let root = scratch("budget-reason");
    let clean_proj = root.join("clean");
    write(
        &clean_proj.join("work.py"),
        "def inc(x):\n    return x + 1\n",
    );
    write(
        &clean_proj.join("test_slow_clean.py"),
        "import time\nfrom work import inc\n\n\ndef test_slow():\n    time.sleep(0.4)\n    assert inc(1) == 2\n",
    );

    let json_out = door(&[
        "--timeout",
        "5",
        "--budget",
        "0.05",
        "--check",
        "--json",
        clean_proj.to_str().unwrap(),
    ]);
    assert_eq!(
        json_out.status.code(),
        Some(0),
        "partial run with zero findings/decorative verdicts must exit 0 under --check"
    );
    let json = String::from_utf8(json_out.stdout).expect("utf8 json");
    assert!(
        json.contains("\"budget_exhausted\": true"),
        "expected top-level budget_exhausted: {json}"
    );
    assert!(
        json.contains("\"status\": \"inconclusive\""),
        "expected inconclusive verdict: {json}"
    );
    assert!(
        json.contains("\"reason\": \"budget_exhausted\""),
        "expected per-file reason=budget_exhausted: {json}"
    );

    let txt_out = door(&[
        "--timeout",
        "5",
        "--budget",
        "0.05",
        clean_proj.to_str().unwrap(),
    ]);
    assert_eq!(txt_out.status.code(), Some(0));
    let txt = String::from_utf8(txt_out.stdout).expect("utf8 text");
    assert!(
        txt.contains("inconclusive - budget exhausted before this file finished"),
        "expected text budget reason line: {txt}"
    );

    // Same budget + a static tautology finding must still exit 1 under --check.
    let flagged_proj = root.join("flagged");
    write(
        &flagged_proj.join("work.py"),
        "def inc(x):\n    return x + 1\n",
    );
    write(
        &flagged_proj.join("test_flagged.py"),
        "import time\nfrom work import inc\n\n\ndef test_slow_const():\n    time.sleep(0.4)\n    assert True\n    assert inc(1) == 2\n",
    );
    let flagged_out = door(&[
        "--timeout",
        "5",
        "--budget",
        "0.05",
        "--check",
        flagged_proj.to_str().unwrap(),
    ]);
    assert_eq!(
        flagged_out.status.code(),
        Some(1),
        "partial run carrying a static finding must still exit 1 under --check"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn test_changed_reports_merge_base_sha_and_fails_safe_on_dynamic_imports() {
    let root = scratch("changed-sha");
    let repo = root.join("repo");

    write(
        &repo.join("pyproject.toml"),
        "[tool.pytest.ini_options]\npythonpath = [\"code\"]\ntestpaths = [\"test\"]\n",
    );
    write(
        &repo.join("code/alpha.py"),
        "def inc(x):\n    return x + 1\n",
    );
    write(
        &repo.join("code/beta.py"),
        "def dec(x):\n    return x - 1\n",
    );
    write(
        &repo.join("test/test_alpha.py"),
        "from alpha import inc\n\n\ndef test_alpha():\n    assert inc(1) == 2\n",
    );
    write(
        &repo.join("test/test_dynamic.py"),
        "import importlib\n\n\ndef test_dyn():\n    mod = importlib.import_module('alpha')\n    assert mod.inc(2) == 3\n",
    );

    let git = |args: &[&str]| -> String {
        let out = Command::new("git")
            .args(["-C"])
            .arg(&repo)
            .args(args)
            .output()
            .expect("git runs");
        assert!(
            out.status.success(),
            "git {:?} failed: {}",
            args,
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    };

    git(&["init", "-b", "main"]);
    git(&["config", "user.name", "Test User"]);
    git(&["config", "user.email", "test@example.com"]);
    git(&["add", "."]);
    git(&["commit", "-m", "base"]);
    let base_sha = git(&["rev-parse", "HEAD"]);
    assert_eq!(base_sha.len(), 40);
    git(&["checkout", "-b", "feature/test"]);

    write(
        &repo.join("test/test_alpha.py"),
        "from alpha import inc\n\n\ndef test_alpha():\n    assert inc(4) == 5\n",
    );
    git(&["add", "test/test_alpha.py"]);
    git(&["commit", "-m", "update test_alpha"]);

    let out_json = door(&["--changed", "main", "--json", repo.to_str().unwrap()]);
    assert_eq!(out_json.status.code(), Some(0));
    let json = String::from_utf8(out_json.stdout).expect("utf8 json");
    assert!(json.contains("\"base\": \"main\""), "{json}");
    assert!(
        json.contains(&format!("\"base_sha\": \"{base_sha}\"")),
        "expected resolved base_sha {base_sha} in scope: {json}"
    );
    assert!(json.contains("\"source\": \"code/alpha.py\""), "{json}");
    assert!(!json.contains("\"source\": \"code/beta.py\""), "{json}");

    let out_txt = door(&["--changed", "main", repo.to_str().unwrap()]);
    assert_eq!(out_txt.status.code(), Some(0));
    let txt = String::from_utf8(out_txt.stdout).expect("utf8 txt");
    assert!(
        txt.contains(&format!("scope base - main ({base_sha})")),
        "expected text scope base SHA line: {txt}"
    );

    // Dynamic import with no stem match must fail safe to mutating project sources (not silent empty).
    let dyn_out = door(&[
        "--file",
        "test/test_dynamic.py",
        "--json",
        repo.to_str().unwrap(),
    ]);
    assert_eq!(dyn_out.status.code(), Some(0));
    let dyn_json = String::from_utf8(dyn_out.stdout).expect("utf8 json");
    assert!(
        dyn_json.contains("\"status\": \"can_fail\""),
        "dynamic import test must fail safe against project sources: {dyn_json}"
    );
    assert!(
        dyn_json.contains("\"source\": \"code/alpha.py\""),
        "{dyn_json}"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn test_pytest_arg_single_multiple_and_space_containing() {
    let root = scratch("pytest-args");
    let proj = root.join("proj");
    write(
        &proj.join("pyproject.toml"),
        "[tool.pytest.ini_options]\nmarkers = [\"smoke: quick\"]\n",
    );
    write(&proj.join("calc.py"), "def inc(x):\n    return x + 1\n");
    write(
        &proj.join("test_calc.py"),
        "import pytest\nfrom calc import inc\n\n\n@pytest.mark.smoke\ndef test_alpha():\n    assert inc(1) == 2\n\n\ndef test_beta():\n    assert inc(2) == 3\n\n\ndef test_gamma():\n    assert inc(3) == 4\n",
    );

    // 1. Single --pytest-arg
    let single = door(&["--pytest-arg=--tb=short", "--json", proj.to_str().unwrap()]);
    assert_eq!(single.status.code(), Some(0));
    let single_json = String::from_utf8(single.stdout).expect("utf8");
    assert!(single_json.contains("\"status\": \"can_fail\""));

    // 2. Multiple --pytest-arg
    let multi = door(&[
        "--pytest-arg",
        "-m",
        "--pytest-arg",
        "smoke",
        "--json",
        proj.to_str().unwrap(),
    ]);
    assert_eq!(multi.status.code(), Some(0));
    let multi_json = String::from_utf8(multi.stdout).expect("utf8");
    assert!(multi_json.contains("\"name\": \"test_alpha\""));
    assert!(multi_json.contains("\"status\": \"can_fail\""));

    // 3. Space-containing --pytest-arg (-k "test_alpha or test_beta")
    let spaced = door(&[
        "--pytest-arg",
        "-k",
        "--pytest-arg",
        "test_alpha or test_beta",
        "--json",
        proj.to_str().unwrap(),
    ]);
    assert_eq!(spaced.status.code(), Some(0));
    let spaced_json = String::from_utf8(spaced.stdout).expect("utf8");
    assert!(
        spaced_json.contains("\"status\": \"can_fail\""),
        "{spaced_json}"
    );
    assert!(
        spaced_json.contains("\"status\": \"baseline_failed\""),
        "test_gamma should be deselected by space-containing -k filter: {spaced_json}"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn test_every_documented_exit_code() {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let agent_proj = manifest.join("examples/agent_written");
    let root = scratch("exit-codes");
    let clean = root.join("clean");
    write(&clean.join("calc.py"), "def inc(x):\n    return x + 1\n");
    write(
        &clean.join("test_calc.py"),
        "from calc import inc\n\n\ndef test_ok():\n    assert inc(1) == 2\n",
    );

    // 0: clean --check, plus decorative without --check
    assert_eq!(
        door(&["--check", clean.to_str().unwrap()]).status.code(),
        Some(0)
    );
    assert_eq!(door(&[agent_proj.to_str().unwrap()]).status.code(), Some(0));

    // 1: decorative/static findings with --check
    assert_eq!(
        door(&["--check", agent_proj.to_str().unwrap()])
            .status
            .code(),
        Some(1)
    );

    // 2: usage error / bad flag / bad --budget / bad --changed
    assert_eq!(door(&["--no-such-flag"]).status.code(), Some(2));
    assert_eq!(
        door(&["--budget", "0", clean.to_str().unwrap()])
            .status
            .code(),
        Some(2)
    );
    assert_eq!(
        door(&["--changed", "no_such_ref_xyz", clean.to_str().unwrap()])
            .status
            .code(),
        Some(2)
    );

    // 143: SIGTERM on Unix
    #[cfg(unix)]
    {
        let sentinel = root.join("sigterm_sentinel");
        fs::create_dir_all(&sentinel).unwrap();
        let pids_file = sentinel.join("pids.txt");
        let pids_tmp = sentinel.join("pids.txt.tmp");
        let slow = root.join("slow_term");
        write(&slow.join("calc.py"), "def inc(x):\n    return x + 1\n");
        write(
            &slow.join("test_hang.py"),
            &format!(
                "import os, sys, time\nfrom calc import inc\n\n\ndef test_hang():\n    with open(r'{}', 'w') as fh:\n        fh.write(str(os.getpid()))\n        fh.flush()\n    os.replace(r'{}', r'{}')\n    time.sleep(60)\n    assert inc(1) == 2\n",
                pids_tmp.display().to_string().replace('\\', "\\\\"),
                pids_tmp.display().to_string().replace('\\', "\\\\"),
                pids_file.display().to_string().replace('\\', "\\\\"),
            ),
        );
        let mut child = Command::new(env!("CARGO_BIN_EXE_ostensible"))
            .env_remove("VIRTUAL_ENV")
            .args(["--timeout", "30", slow.to_str().unwrap()])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("ostensible spawns");
        let opid = child.id();
        let pids = wait_for_pids(&pids_file, 1);
        unsafe {
            kill(opid as i32, 15);
        }
        let status = child.wait().expect("ostensible exits");
        assert_eq!(status.code(), Some(143));
        std::thread::sleep(Duration::from_millis(100));
        assert!(!process_alive(pids[0]));
    }

    let _ = fs::remove_dir_all(&root);
}
