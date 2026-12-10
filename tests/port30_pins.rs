//! PORT30 pins: canonical ancestor link copying on Unix,
//! relative ancestor settings_source sanitization, resilience
//! against non-UTF8 and syntax-broken Python files during
//! project analysis, and the --completions CLI door.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use ostensible::analyse_project;

static COUNTER: AtomicU32 = AtomicU32::new(0);

// Mechanical consequence of PORT31 adding --budget, --changed, --file, and --pytest-arg to LONG_FLAGS.
const FLAG_NAMES: [&str; 12] = [
    "help",
    "json",
    "timeout",
    "budget",
    "python",
    "changed",
    "file",
    "pytest-arg",
    "check",
    "version",
    "jobs",
    "completions",
];

fn scratch(slug: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let root = std::env::temp_dir().join(format!(
        "ostensible-port30-{}-{n}-{slug}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("scratch directory stands");
    root
}

fn door(args: &[&str]) -> (i32, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_ostensible"))
        .env_remove("VIRTUAL_ENV")
        .args(args)
        .output()
        .expect("ostensible runs");
    (
        output.status.code().expect("exit code"),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[cfg(unix)]
#[test]
fn test_symlinked_parent_root_carries_internal_absolute_directory_link() {
    let root = scratch("sym-parent");
    let real_parent = root.join("real-workspace");
    let link_parent = root.join("link-workspace");
    let proj_real = real_parent.join("proj");
    let pkg_real = proj_real.join("pkg");
    fs::create_dir_all(&pkg_real).expect("real project builds");
    fs::write(pkg_real.join("__init__.py"), "").expect("init writes");
    fs::write(
        pkg_real.join("math_ops.py"),
        "def inc(x):\n    return x + 1\n",
    )
    .expect("module writes");
    std::os::unix::fs::symlink(&real_parent, &link_parent).expect("parent symlink stands");

    let proj_via_link = link_parent.join("proj");
    std::os::unix::fs::symlink(proj_via_link.join("pkg"), proj_real.join("alias_pkg"))
        .expect("internal absolute link via symlinked parent stands");
    fs::write(
        proj_real.join("test_ops.py"),
        "from alias_pkg.math_ops import inc\n\n\ndef test_inc():\n    assert inc(4) == 5\n",
    )
    .expect("test writes");

    let analysis = analyse_project(&proj_via_link, 20.0, Path::new("python3"))
        .expect("analysis succeeds through symlinked parent");
    let _ = fs::remove_dir_all(&root);
    assert_eq!(analysis.verdicts.len(), 1);
    assert!(analysis.verdicts[0].baseline_ok);
    assert!(analysis.verdicts[0].outcomes.iter().any(|o| o.killed));
}

#[test]
fn test_ancestor_settings_source_is_relative_and_never_leaks_host_path() {
    let root = scratch("ancestor-cfg");
    let outer = root.join("secret-host-dir");
    let mid = outer.join("team");
    let proj = mid.join("service");
    fs::create_dir_all(&proj).expect("nested project stands");
    fs::write(
        outer.join("pytest.ini"),
        "[pytest]\npython_files = check_*.py\n",
    )
    .expect("ancestor pytest.ini writes");
    fs::write(proj.join("calc.py"), "def double(x):\n    return x * 2\n").expect("source writes");
    fs::write(
        proj.join("check_calc.py"),
        "from calc import double\n\n\ndef test_double():\n    assert double(3) == 6\n",
    )
    .expect("test writes");

    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("analysis with ancestor config succeeds");
    let rendered = ostensible::report::to_text(&analysis);
    let _ = fs::remove_dir_all(&root);

    assert_eq!(analysis.settings_source.as_deref(), Some("../.."));
    assert!(
        !rendered.contains("secret-host-dir"),
        "report leaked raw host directory name: {rendered}"
    );
    assert!(rendered.contains("collection settings source - ../.."));
}

#[test]
fn test_parent_settings_source_one_level_up_spells_single_dot_dot() {
    let root = scratch("parent-cfg");
    let outer = root.join("parent-secret");
    let proj = outer.join("pkg");
    fs::create_dir_all(&proj).expect("project stands");
    fs::write(
        outer.join("pytest.ini"),
        "[pytest]\npython_functions = verify_*\n",
    )
    .expect("parent pytest.ini writes");
    fs::write(proj.join("calc.py"), "def add(a, b):\n    return a + b\n").expect("source writes");
    fs::write(
        proj.join("test_calc.py"),
        "from calc import add\n\n\ndef verify_add():\n    assert add(1, 2) == 3\n",
    )
    .expect("test writes");

    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("analysis with parent config succeeds");
    let _ = fs::remove_dir_all(&root);
    assert_eq!(analysis.settings_source.as_deref(), Some(".."));
}

#[test]
fn test_unparseable_and_non_utf8_python_files_do_not_abort_valid_analysis() {
    let root = scratch("resilience");
    let proj = root.join("proj");
    fs::create_dir_all(&proj).expect("project stands");
    fs::write(proj.join("calc.py"), "def step(x):\n    return x + 1\n").expect("valid source");
    fs::write(
        proj.join("test_calc.py"),
        "from calc import step\nif False:\n    import broken_syntax, binary_blob\n\n\ndef test_step():\n    assert step(2) == 3\n",
    )
    .expect("valid test");
    fs::write(proj.join("broken_syntax.py"), "def oops(:\n    pass\n")
        .expect("broken syntax source writes");
    fs::write(proj.join("binary_blob.py"), [0xff, 0xfe, 0x00, b'\n'])
        .expect("non-utf8 source writes");
    let deep_expr = ["1"; 345].join(" + ");
    let scanner_deep_conftest = format!(
        "import pytest\nfrom unittest.mock import Mock\n\n@pytest.fixture\ndef deep_mock():\n    m = Mock()\n    m.run.return_value = {deep_expr}\n    return m\n"
    );
    assert!(
        ostensible::pyscan::scan_source(
            "",
            "conftest.py",
            None,
            Some(std::slice::from_ref(&scanner_deep_conftest)),
        )
        .is_err(),
        "deep conftest fixture must exceed scanner unparse bound"
    );
    fs::write(proj.join("conftest.py"), &scanner_deep_conftest)
        .expect("scanner-refused conftest writes");
    let broken_sub = proj.join("broken_sub");
    fs::create_dir_all(&broken_sub).unwrap();
    fs::write(
        broken_sub.join("conftest.py"),
        "def broken_fixture(:\n    pass\n",
    )
    .expect("broken sub conftest writes");
    fs::write(
        broken_sub.join("test_sub.py"),
        "def test_sub_broken(:\n    pass\n",
    )
    .expect("broken sub test writes");
    fs::write(
        proj.join("test_broken_syntax.py"),
        "def test_bad(:\n    assert True\n",
    )
    .expect("broken test writes");
    fs::write(proj.join("test_bad_utf8.py"), [0xff, 0xfe, 0x00, b'\n'])
        .expect("non-utf8 test writes");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let unread = proj.join("unreadable_mod.py");
        fs::write(&unread, "x = 1\n").unwrap();
        let _ = fs::set_permissions(&unread, fs::Permissions::from_mode(0o000));
    }

    assert!(ostensible::pyscan::scan_source("def bad(:\n", "bad.py", None, None).is_err());
    assert!(ostensible::pyselect::selectable_test_items("def bad(:\n", None).is_err());
    assert!(ostensible::generate_mutants("def bad(:\n").is_err());

    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("valid sibling tests still analyse cleanly");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(
            proj.join("unreadable_mod.py"),
            fs::Permissions::from_mode(0o644),
        );
    }
    let _ = fs::remove_dir_all(&root);

    assert_eq!(analysis.verdicts.len(), 1);
    assert_eq!(analysis.verdicts[0].path, "test_calc.py");
    assert!(analysis.verdicts[0].baseline_ok);
    assert!(analysis.verdicts[0].outcomes.iter().any(|o| o.killed));
}

#[test]
fn test_completions_door_emits_all_four_shell_scripts_with_every_flag() {
    for (shell, marker) in [
        ("bash", "complete -F _ostensible ostensible"),
        ("zsh", "#compdef ostensible"),
        ("fish", "complete -c ostensible"),
        (
            "powershell",
            "Register-ArgumentCompleter -CommandName ostensible",
        ),
    ] {
        let (code, stdout, stderr) = door(&["--completions", shell]);
        assert_eq!(code, 0, "{shell} completions failed: {stderr}");
        assert!(
            stdout.contains(marker),
            "{shell} missing {marker}: {stdout}"
        );
        for flag in FLAG_NAMES {
            let needle = if shell == "fish" {
                format!("-l {flag}")
            } else {
                format!("--{flag}")
            };
            assert!(
                stdout.contains(&needle),
                "{shell} script missing {needle}: {stdout}"
            );
        }
    }
}

#[test]
fn test_completions_equals_and_prefix_forms_answer_without_project() {
    let (code_eq, out_eq, _) = door(&["--completions=zsh"]);
    assert_eq!(code_eq, 0);
    assert!(out_eq.contains("#compdef ostensible"));

    let (code_pre, out_pre, _) = door(&["--co", "bash"]);
    assert_eq!(code_pre, 0);
    assert!(out_pre.contains("complete -F _ostensible ostensible"));
}

#[test]
fn test_completions_invalid_or_missing_shell_refuses_at_exit_two() {
    let (code_missing, _, err_missing) = door(&["--completions"]);
    assert_eq!(code_missing, 2);
    assert!(
        err_missing.contains("ostensible: error: argument --completions: expected one argument"),
        "got {err_missing}"
    );

    let (code_bad, _, err_bad) = door(&["--completions", "csh"]);
    assert_eq!(code_bad, 2);
    assert!(
        err_bad.contains(
            "ostensible: error: argument --completions: invalid choice csh (choose from bash, zsh, fish, powershell)"
        ),
        "got {err_bad}"
    );
}

#[test]
fn test_bare_c_prefix_is_ambiguous_while_ch_and_co_resolve() {
    let demo = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("examples")
        .join("demo_project")
        .display()
        .to_string();
    let (code_c, _, err_c) = door(&["--c", &demo]);
    assert_eq!(code_c, 2);
    assert!(err_c.contains("ostensible: error: unrecognized argument --c"));

    // Mechanical consequence of PORT31-4 adding --changed alongside --check:
    // --ch is now ambiguous while --che resolves uniquely to --check.
    let (code_ch, _, err_ch) = door(&["--ch", &demo]);
    assert_eq!(code_ch, 2);
    assert!(err_ch.contains("ostensible: error: unrecognized argument --ch"));

    let (code_che, _, _) = door(&["--che", &demo]);
    assert_eq!(
        code_che, 1,
        "--che resolves to --check and exits 1 on demo_project"
    );
}

#[test]
fn test_demo_reports_stay_byte_identical_under_port30() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let demo = root.join("examples/demo_project").display().to_string();
    let expected_txt = fs::read_to_string(root.join("examples/demo_report.txt")).unwrap();
    let expected_json = fs::read_to_string(root.join("examples/demo_report.json")).unwrap();

    let (c1, out_txt, _) = door(&[&demo]);
    assert_eq!(c1, 0);
    assert_eq!(out_txt, expected_txt);

    let (c2, out_json, _) = door(&["--json", &demo]);
    assert_eq!(c2, 0);
    assert_eq!(out_json, expected_json);
}

#[cfg(unix)]
#[test]
fn test_chained_relative_symlink_cannot_escape_scratch_directory() {
    let root = scratch("chained-sym");
    let outside_dir = root.join("outside-secret-dir");
    fs::create_dir_all(&outside_dir).unwrap();
    fs::write(outside_dir.join("secret.py"), "SECRET = 99\n").unwrap();

    let proj = root.join("proj");
    fs::create_dir_all(proj.join("a/b/c")).unwrap();
    std::os::unix::fs::symlink("../../..", proj.join("a/b/c/root_alias")).unwrap();
    std::os::unix::fs::symlink(
        "a/b/c/root_alias/../outside-secret-dir",
        proj.join("escaped_dir"),
    )
    .unwrap();
    std::os::unix::fs::symlink(
        "missing_hop/../../outside-secret-dir/secret.py",
        proj.join("unresolved_parent_escape"),
    )
    .unwrap();
    std::os::unix::fs::symlink("missing_internal.py", proj.join("dangling_internal")).unwrap();
    std::os::unix::fs::symlink("../proj/calc.py", proj.join("reenter_calc.py")).unwrap();
    fs::write(proj.join("calc.py"), "def inc(x):\n    return x + 1\n").unwrap();
    fs::write(
        proj.join("test_calc.py"),
        "import os, pathlib\nfrom calc import inc\n\n\ndef test_no_escape():\n    here = pathlib.Path(__file__).parent\n    p = here / 'escaped_dir'\n    u = here / 'unresolved_parent_escape'\n    d = here / 'dangling_internal'\n    r = here / 'reenter_calc.py'\n    assert not p.exists() and not p.is_symlink()\n    assert not u.exists() and not u.is_symlink()\n    assert d.is_symlink()\n    assert r.is_symlink() and os.path.realpath(r) == os.path.realpath(here / 'calc.py')\n    assert inc(1) == 2\n",
    )
    .unwrap();

    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("analysis runs with chained escape link stripped");
    let _ = fs::remove_dir_all(&root);
    assert_eq!(analysis.verdicts.len(), 1);
    assert!(
        analysis.verdicts[0].baseline_ok,
        "escaped_dir symlink must not exist inside scratch"
    );
    assert!(analysis.verdicts[0].outcomes.iter().any(|o| o.killed));
}
