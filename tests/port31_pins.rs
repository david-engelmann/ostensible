//! PORT31 pins: strict per-file timeout enforcement and PGID kill (OS-D1),
//! SIGTERM clean exit teardown (OS-D2), total wall-clock run budget (OS-D3),
//! --changed and --file PR scoping with static AST import pairing (OS-D4),
//! --pytest-arg CI passthrough (OS-D5), pure-memory inspect_source_str (PORT31-6),
//! and byte-identical demo report preservation.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use ostensible::pyscan::scan_source;
use ostensible::{analyse_project, generate_mutants, inspect_source_str, parse_settings_str};

static COUNTER: AtomicU32 = AtomicU32::new(0);

fn scratch(slug: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let root = std::env::temp_dir().join(format!(
        "ostensible-port31-{}-{n}-{slug}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("scratch directory stands");
    root
}

fn write(path: &Path, text: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("parent directory builds");
    }
    fs::write(path, text).expect("fixture file writes");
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
#[test]
fn test_per_file_timeout_enforced_without_item_multiplier_and_kills_grandchild() {
    let root = scratch("os-d1-timeout");
    let proj = root.join("proj");
    let sentinel = root.join("sentinel");
    fs::create_dir_all(&sentinel).unwrap();
    // Recorded correction: publish gc.pid atomically via .tmp + os.replace so post-run reads never race a partial write.
    let pid_file = sentinel.join("gc.pid");
    let pid_tmp = sentinel.join("gc.pid.tmp");
    let pid_file_str = pid_file.display().to_string().replace('\\', "\\\\");
    let pid_tmp_str = pid_tmp.display().to_string().replace('\\', "\\\\");

    write(&proj.join("calc.py"), "def add(a, b):\n    return a + b\n");
    write(
        &proj.join("test_slow.py"),
        &format!(
            "import os, subprocess, sys, time\nfrom calc import add\n\n\ndef test_spawns_grandchild():\n    proc = subprocess.Popen([sys.executable, '-c', 'import time; time.sleep(60)'])\n    with open(r'{pid_tmp_str}', 'w') as fh:\n        fh.write(str(proc.pid))\n        fh.flush()\n    os.replace(r'{pid_tmp_str}', r'{pid_file_str}')\n    time.sleep(30)\n\n\ndef test_a():\n    assert add(1, 1) == 2\n\n\ndef test_b():\n    assert add(1, 1) == 2\n\n\ndef test_c():\n    assert add(1, 1) == 2\n\n\ndef test_d():\n    assert add(1, 1) == 2\n"
        ),
    );

    let start = Instant::now();
    // 5 items with timeout=2.5s: under the old 5*2.5=12.5s multiplier, this slept past 12s;
    // under strict per-file timeout it kills the process group around 2.5s.
    let analysis = analyse_project(&proj, 2.5, Path::new("python3")).expect("analysis completes");
    let elapsed = start.elapsed();

    assert!(
        elapsed < Duration::from_secs(7),
        "strict per-file timeout took too long: {elapsed:?}"
    );
    assert_eq!(analysis.verdicts.len(), 1);
    assert_eq!(analysis.verdicts[0].status(), "inconclusive");

    std::thread::sleep(Duration::from_millis(100));
    let gc_pid: i32 = fs::read_to_string(&pid_file)
        .expect("grandchild pid was recorded")
        .trim()
        .parse()
        .expect("valid pid integer");
    assert!(
        !process_alive(gc_pid),
        "grandchild pid {gc_pid} survived timeout kill"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn test_whole_file_baseline_timeout_reports_inconclusive() {
    let root = scratch("os-d1-whole-timeout");
    let proj = root.join("proj");
    write(&proj.join("calc.py"), "def inc(x):\n    return x + 1\n");
    write(
        &proj.join("test_dyn.py"),
        "import time\nfrom calc import inc\n\n\ndef _make():\n    def inner():\n        time.sleep(10)\n        assert inc(1) == 2\n    return inner\n\n\ntest_generated = _make()\n",
    );

    let analysis = analyse_project(&proj, 1.0, Path::new("python3")).expect("analysis answers");
    assert_eq!(analysis.verdicts.len(), 1);
    assert!(analysis.verdicts[0].whole_file);
    assert_eq!(
        analysis.verdicts[0].status(),
        "inconclusive",
        "whole-file baseline timeout must report inconclusive rather than baseline_failed"
    );
    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn test_sigterm_kills_child_process_group_and_cleans_scratch_dirs() {
    let root = scratch("os-d2-sigterm");
    let proj = root.join("proj");
    let sentinel = root.join("sentinel");
    fs::create_dir_all(&sentinel).unwrap();
    // Recorded correction: publish pids.txt atomically via .tmp + os.replace so `while !pids_file.is_file()` never observes a 0-byte file under parallel load.
    let pids_file = sentinel.join("pids.txt");
    let pids_tmp = sentinel.join("pids.txt.tmp");
    let pids_file_str = pids_file.display().to_string().replace('\\', "\\\\");
    let pids_tmp_str = pids_tmp.display().to_string().replace('\\', "\\\\");

    write(&proj.join("calc.py"), "def inc(x):\n    return x + 1\n");
    write(
        &proj.join("test_hang.py"),
        &format!(
            "import os, subprocess, sys, time\nfrom calc import inc\n\n\ndef test_hang():\n    gc = subprocess.Popen([sys.executable, '-c', 'import time; time.sleep(60)'])\n    with open(r'{pids_tmp_str}', 'w') as fh:\n        fh.write(f'{{os.getpid()}},{{gc.pid}}')\n        fh.flush()\n    os.replace(r'{pids_tmp_str}', r'{pids_file_str}')\n    time.sleep(60)\n    assert inc(1) == 2\n"
        ),
    );

    let mut child = Command::new(env!("CARGO_BIN_EXE_ostensible"))
        .env_remove("VIRTUAL_ENV")
        .args(["--timeout", "30", proj.to_str().unwrap()])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("ostensible binary spawns");
    let opid = child.id();

    let deadline = Instant::now() + Duration::from_secs(15);
    while !pids_file.is_file() {
        assert!(
            Instant::now() < deadline,
            "timed out waiting for pytest child to start"
        );
        std::thread::sleep(Duration::from_millis(25));
    }

    let raw_pids = fs::read_to_string(&pids_file).expect("pids file reads");
    let parts: Vec<i32> = raw_pids
        .trim()
        .split(',')
        .map(|s| s.parse::<i32>().expect("pid integer"))
        .collect();
    assert_eq!(parts.len(), 2);
    let (pytest_pid, gc_pid) = (parts[0], parts[1]);

    // Confirm a scratch directory exists for this ostensible pid before signaling.
    let tmp_prefix = format!("ostensible-{opid}-");
    let has_scratch_before = fs::read_dir(std::env::temp_dir())
        .unwrap()
        .flatten()
        .any(|e| e.file_name().to_string_lossy().starts_with(&tmp_prefix));
    assert!(
        has_scratch_before,
        "expected active scratch dir {tmp_prefix}*"
    );

    // Send SIGTERM to ostensible.
    unsafe {
        kill(opid as i32, 15);
    }
    let status = child.wait().expect("ostensible exits after SIGTERM");
    assert!(!status.success(), "SIGTERM run must exit non-zero");

    std::thread::sleep(Duration::from_millis(150));
    assert!(
        !process_alive(pytest_pid),
        "pytest pid {pytest_pid} survived SIGTERM"
    );
    assert!(
        !process_alive(gc_pid),
        "grandchild pid {gc_pid} survived SIGTERM"
    );

    let leftover_scratch: Vec<String> = fs::read_dir(std::env::temp_dir())
        .unwrap()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            if name.starts_with(&tmp_prefix) {
                Some(name)
            } else {
                None
            }
        })
        .collect();
    assert!(
        leftover_scratch.is_empty(),
        "leftover scratch directories after SIGTERM: {leftover_scratch:?}"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn test_budget_caps_runtime_marks_unjudged_inconclusive_and_validates_flag() {
    let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("examples")
        .join("demo_project")
        .display()
        .to_string();
    for bad in ["0", "-1", "abc"] {
        let out = door(&["--budget", bad, &demo]);
        assert_eq!(out.status.code(), Some(2));
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(
            err.contains(&format!(
                "ostensible: error: argument --budget: invalid float value {bad}"
            )),
            "unexpected refusal for --budget {bad}: {err}"
        );
    }

    let root = scratch("os-d3-budget");
    let proj = root.join("proj");
    for i in 1..=4 {
        write(
            &proj.join(format!("m{i}.py")),
            &format!("def fn{i}():\n    return {i}\n"),
        );
        write(
            &proj.join(format!("test_m{i}.py")),
            &format!(
                "import time\nfrom m{i} import fn{i}\n\n\ndef test_fn{i}():\n    time.sleep(1.1)\n    assert fn{i}() == {i}\n"
            ),
        );
    }

    let start = Instant::now();
    let out = door(&[
        "--budget",
        "1.6",
        "--timeout",
        "3.0",
        "--jobs",
        "1",
        "--json",
        proj.to_str().unwrap(),
    ]);
    let elapsed = start.elapsed();
    assert_eq!(out.status.code(), Some(0));
    assert!(
        elapsed < Duration::from_secs(6),
        "budget run exceeded budget + 1 file timeout: {elapsed:?}"
    );

    let json = String::from_utf8(out.stdout).expect("valid utf8 json");
    assert!(json.contains("\"budget_exhausted\": true"), "json: {json}");
    assert!(json.contains("\"budget_seconds\": 1.6"), "json: {json}");
    assert!(
        json.contains("\"status\": \"inconclusive\""),
        "unjudged files must be inconclusive: {json}"
    );
    assert!(
        !json.contains("\"status\": \"decorative_candidate\""),
        "unjudged files must never be marked decorative_candidate: {json}"
    );

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn test_changed_and_file_scoping_judge_only_selected_tests_and_imported_sources() {
    let root = scratch("os-d4-scope");
    let repo = root.join("repo");
    fs::create_dir_all(&repo).unwrap();

    let git = |args: &[&str]| {
        let out = Command::new("git")
            .args(["-C"])
            .arg(&repo)
            .args(args)
            .env("GIT_AUTHOR_NAME", "Tester")
            .env("GIT_AUTHOR_EMAIL", "tester@example.com")
            .env("GIT_COMMITTER_NAME", "Tester")
            .env("GIT_COMMITTER_EMAIL", "tester@example.com")
            .output()
            .expect("git runs");
        assert!(
            out.status.success(),
            "git {:?} failed: {}",
            args,
            String::from_utf8_lossy(&out.stderr)
        );
    };

    git(&["init", "-b", "main"]);
    write(&repo.join("calc.py"), "def add(a, b):\n    return a + b\n");
    write(&repo.join("other.py"), "def mul(a, b):\n    return a * b\n");
    write(
        &repo.join("test_calc.py"),
        "from calc import add\n\n\ndef test_add():\n    assert add(2, 3) == 5\n",
    );
    write(
        &repo.join("test_other.py"),
        "from other import mul\n\n\ndef test_mul():\n    assert mul(2, 3) == 6\n",
    );
    git(&["add", "."]);
    git(&["commit", "-m", "base"]);
    git(&["checkout", "-b", "feature/pr"]);

    // Modify test_calc.py and add untracked test_extra.py (both importing calc only).
    write(
        &repo.join("test_calc.py"),
        "from calc import add\n\n\ndef test_add():\n    assert add(4, 5) == 9\n",
    );
    write(
        &repo.join("test_extra.py"),
        "import calc\n\n\ndef test_extra():\n    assert calc.add(1, 2) == 3\n",
    );

    let out = door(&["--changed", "main", "--json", repo.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(0));
    let json = String::from_utf8(out.stdout).expect("utf8 json");
    assert!(
        json.contains("\"base\": \"main\""),
        "missing base in scope: {json}"
    );
    assert!(
        json.contains("\"test_calc.py\""),
        "missing test_calc.py: {json}"
    );
    assert!(
        json.contains("\"test_extra.py\""),
        "missing test_extra.py: {json}"
    );
    assert!(
        !json.contains("\"test_other.py\""),
        "unchanged test_other.py must not be judged: {json}"
    );
    assert!(
        !json.contains("\"source\": \"other.py\""),
        "unimported other.py must not be mutated: {json}"
    );
    assert!(
        json.contains("\"source\": \"calc.py\""),
        "imported calc.py must be mutated: {json}"
    );

    // Explicit --file scoping
    let out_file = door(&["--file", "test_other.py", "--json", repo.to_str().unwrap()]);
    assert_eq!(out_file.status.code(), Some(0));
    let file_json = String::from_utf8(out_file.stdout).expect("utf8 json");
    assert!(file_json.contains("\"test_other.py\""));
    assert!(!file_json.contains("\"test_calc.py\""));
    assert!(file_json.contains("\"source\": \"other.py\""));
    assert!(!file_json.contains("\"source\": \"calc.py\""));

    // Invalid base ref refuses at exit 2
    let bad = door(&["--changed", "no_such_ref_123", repo.to_str().unwrap()]);
    assert_eq!(bad.status.code(), Some(2));

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn test_pytest_arg_passthrough_and_split_code_test_ci_layout() {
    let root = scratch("os-d5-ci");
    let proj = root.join("bgv3_sample");
    write(
        &proj.join("pyproject.toml"),
        "[tool.pytest.ini_options]\npythonpath = [\"code\"]\ntestpaths = [\"test\"]\nmarkers = [\"smoke: quick check\", \"slow: slow check\"]\n",
    );
    write(
        &proj.join("code/service.py"),
        "def compute(x):\n    return x + 10\n",
    );
    write(
        &proj.join("test/conftest.py"),
        "import os\nimport pytest\n\n\n@pytest.fixture\ndef token():\n    val = os.environ.get('SERVICE_READY')\n    assert val == 'yes'\n    return val\n",
    );
    write(
        &proj.join("test/test_service.py"),
        "import pytest\nfrom service import compute\n\n\n@pytest.mark.smoke\ndef test_smoke(token):\n    assert token == 'yes'\n    assert compute(5) == 15\n\n\n@pytest.mark.slow\ndef test_slow(token):\n    assert compute(1) == 11\n",
    );

    let out = Command::new(env!("CARGO_BIN_EXE_ostensible"))
        .env_remove("VIRTUAL_ENV")
        .env("SERVICE_READY", "yes")
        .args([
            "--pytest-arg",
            "-m",
            "--pytest-arg",
            "smoke",
            "--json",
            proj.to_str().unwrap(),
        ])
        .output()
        .expect("ostensible runs");
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let json = String::from_utf8(out.stdout).expect("utf8 json");
    assert!(json.contains("\"name\": \"test_smoke\""));
    assert!(json.contains("\"status\": \"can_fail\""), "json: {json}");
    // Because -m smoke deselected test_slow, batched JUnit has no test_slow case -> baseline_failed,
    // proving -m smoke was forwarded to pytest alongside pyproject pythonpath and env var.
    assert!(json.contains("\"name\": \"test_slow\""));
    assert!(
        json.contains("\"status\": \"baseline_failed\""),
        "json: {json}"
    );

    // Also verify equals form --pytest-arg=-k and --pytest-arg=test_smoke
    let out_eq = Command::new(env!("CARGO_BIN_EXE_ostensible"))
        .env_remove("VIRTUAL_ENV")
        .env("SERVICE_READY", "yes")
        .args([
            "--pytest-arg=-k",
            "--pytest-arg=test_smoke",
            "--json",
            proj.to_str().unwrap(),
        ])
        .output()
        .expect("ostensible runs");
    assert_eq!(out_eq.status.code(), Some(0));
    let eq_json = String::from_utf8(out_eq.stdout).expect("utf8 json");
    assert!(eq_json.contains("\"status\": \"can_fail\""));

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn test_pure_memory_inspect_source_str_and_parse_settings_str() {
    let settings = parse_settings_str(
        "pytest.toml",
        "[pytest]\npython_functions = [\"check_*\"]\n",
    );
    let test_src = "from unittest.mock import Mock\n\ndef check_mock(shared_mock):\n    assert shared_mock.ping() == 7\n\ndef ignored_helper():\n    assert True\n";
    let code_src = "def ping():\n    return 7\n";
    let conftest_src = "import pytest\nfrom unittest.mock import Mock\n\n@pytest.fixture\ndef shared_mock():\n    m = Mock()\n    m.ping.return_value = 7\n    return m\n";
    let supply = vec![conftest_src.to_string()];

    let inspection =
        inspect_source_str(test_src, "check_api.py", code_src, &supply, Some(&settings));
    let expected_findings =
        scan_source(test_src, "check_api.py", Some(&settings), Some(&supply)).unwrap();
    let expected_mutants = generate_mutants(code_src).unwrap();

    assert_eq!(inspection.test_items, vec!["check_mock"]);
    assert_eq!(inspection.static_findings, expected_findings);
    assert_eq!(inspection.static_findings.len(), 1);
    assert_eq!(inspection.static_findings[0].kind, "mock_return_value");
    assert_eq!(inspection.mutants, expected_mutants);
    assert!(!inspection.mutants.is_empty());
    let rendered = inspection.to_json();
    assert!(rendered.contains("\"schema\": \"ostensible-inspect/1\""));
}

#[test]
fn test_demo_and_agent_written_reports_remain_byte_identical() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    for (proj, txt, json) in [
        (
            "examples/demo_project",
            "examples/demo_report.txt",
            "examples/demo_report.json",
        ),
        (
            "examples/agent_written",
            "examples/agent_written_report.txt",
            "examples/agent_written_report.json",
        ),
    ] {
        let proj_path = root.join(proj).display().to_string();
        let expected_txt = fs::read(root.join(txt)).expect("expected txt reads");
        let expected_json = fs::read(root.join(json)).expect("expected json reads");

        let out_txt = door(&[&proj_path]);
        assert_eq!(out_txt.status.code(), Some(0));
        assert_eq!(out_txt.stdout, expected_txt, "{txt} drifted");

        let out_json = door(&["--json", &proj_path]);
        assert_eq!(out_json.status.code(), Some(0));
        assert_eq!(out_json.stdout, expected_json, "{json} drifted");
    }
}
