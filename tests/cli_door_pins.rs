//! PORT27 pins. The version door, the check mode, and the
//! named refusals, proven over the built binary, the committed
//! demo project, and synthetic projects the suite writes itself.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use ostensible::cli::USAGE;

fn door(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ostensible"))
        .args(args)
        .env_remove("VIRTUAL_ENV")
        .output()
        .expect("the door runs")
}

fn demo_project() -> String {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("examples")
        .join("demo_project");
    path.to_str().expect("demo path is text").to_string()
}

fn scratch(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "ostensible-port27-pins-{}-{name}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("pin scratch builds");
    root
}

fn write_project(root: &Path, files: &[(&str, &str)]) -> String {
    let project = root.join("proj");
    std::fs::create_dir_all(&project).expect("project builds");
    for (name, text) in files {
        std::fs::write(project.join(name), text).expect("project file writes");
    }
    project.to_str().expect("project path is text").to_string()
}

fn clean_project(root: &Path) -> String {
    write_project(
        root,
        &[
            ("calc.py", "def add(a, b):\n    return a + b\n"),
            (
                "test_calc.py",
                "from calc import add\n\n\ndef test_add():\n    assert add(2, 3) == 5\n",
            ),
        ],
    )
}

fn decorative_project(root: &Path) -> String {
    write_project(
        root,
        &[
            ("calc.py", "def add(a, b):\n    return a + b\n"),
            (
                "test_calc.py",
                "from calc import add\n\n\ndef test_add_runs():\n    add(2, 3)\n",
            ),
        ],
    )
}

fn finding_project(root: &Path) -> String {
    write_project(
        root,
        &[
            ("calc.py", "def add(a, b):\n    return a + b\n"),
            (
                "test_api.py",
                "from unittest.mock import Mock\n\nfrom calc import add\n\n\ndef test_fetch_returns_what_it_was_told():\n    client = Mock()\n    client.fetch.return_value = 42\n    result = client.fetch()\n    assert result == 42\n\n\ndef test_add():\n    assert add(2, 3) == 5\n",
            ),
        ],
    )
}

fn stderr_text(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr is text")
}

fn stdout_text(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout is text")
}

fn version_line() -> String {
    format!("ostensible {}\n", env!("CARGO_PKG_VERSION"))
}

fn refusal(error_line: &str) -> String {
    format!("{USAGE}\n{error_line}\n")
}

#[test]
fn test_the_version_flag_prints_the_version_and_exits_zero() {
    let output = door(&["--version"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout_text(&output), version_line());
}

#[test]
fn test_the_short_version_flag_prints_the_version() {
    let output = door(&["-V"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout_text(&output), version_line());
}

#[test]
fn test_an_abbreviated_version_flag_stands_for_the_flag() {
    let output = door(&["--vers"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout_text(&output), version_line());
}

#[test]
fn test_the_version_door_fires_wherever_it_stands() {
    let output = door(&["--bogus", "--version"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout_text(&output), version_line());
}

#[test]
fn test_a_version_flag_with_a_value_refuses_naming_the_flag() {
    let demo = demo_project();
    let output = door(&["--version=x", &demo]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr_text(&output),
        refusal("ostensible: error: argument --version: ignored explicit argument x")
    );
}

#[test]
fn test_the_usage_line_names_the_new_flags() {
    let output = door(&["--help"]);
    assert_eq!(output.status.code(), Some(0));
    assert!(
        stdout_text(&output).starts_with(
            // Mechanical consequence of PORT30-4, PORT31, and PORT37 adding CLI flags to USAGE.
            "usage: ostensible [--json] [--format FORMAT] [--static-only] [--timeout SECONDS] [--budget SECONDS] [--python PATH] [--changed BASE] [--file PATH] [--pytest-arg ARG] [--check] [--version] [--jobs N] [--completions SHELL] <project>"
        )
    );
}

#[test]
fn test_the_help_names_the_check_and_version_options() {
    let output = door(&["--help"]);
    let text = stdout_text(&output);
    assert!(text.contains("--check"));
    assert!(text.contains("-V, --version"));
}

#[test]
fn test_the_check_flag_exits_zero_on_a_clean_project() {
    let root = scratch("check-clean");
    let project = clean_project(&root);
    let plain = door(&[&project]);
    assert_eq!(plain.status.code(), Some(0));
    let checked = door(&[&project, "--check"]);
    assert_eq!(checked.status.code(), Some(0));
    assert_eq!(stdout_text(&checked), stdout_text(&plain));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn test_the_check_flag_exits_one_on_a_decorative_project() {
    let root = scratch("check-decorative");
    let project = decorative_project(&root);
    let plain = door(&[&project]);
    assert_eq!(plain.status.code(), Some(0));
    let checked = door(&[&project, "--check"]);
    assert_eq!(checked.status.code(), Some(1));
    assert_eq!(stdout_text(&checked), stdout_text(&plain));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn test_the_check_flag_exits_one_on_a_static_finding_alone() {
    let root = scratch("check-finding");
    let project = finding_project(&root);
    let plain = door(&[&project]);
    assert_eq!(plain.status.code(), Some(0));
    assert!(stdout_text(&plain).contains("can_fail"));
    let checked = door(&[&project, "--check"]);
    assert_eq!(checked.status.code(), Some(1));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn test_the_check_flag_stands_under_json() {
    let demo = demo_project();
    let output = door(&[&demo, "--json", "--check"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stdout_text(&output).starts_with('{'));
}

#[test]
fn test_the_check_flag_refusal_stays_at_two() {
    let output = door(&["--check", "no_such_project_here"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr_text(&output),
        "project directory not found - no_such_project_here\n"
    );
}

#[test]
fn test_an_unknown_flag_refusal_names_the_flag() {
    let demo = demo_project();
    let output = door(&[&demo, "--bogus"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr_text(&output),
        refusal("ostensible: error: unrecognized argument --bogus")
    );
}

#[test]
fn test_an_unknown_short_token_refusal_names_the_token() {
    let demo = demo_project();
    let output = door(&[&demo, "-x"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr_text(&output),
        refusal("ostensible: error: unrecognized argument -x")
    );
}

#[test]
fn test_a_missing_timeout_value_refusal_names_the_flag() {
    let demo = demo_project();
    let output = door(&[&demo, "--timeout"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr_text(&output),
        refusal("ostensible: error: argument --timeout: expected one argument")
    );
}

#[test]
fn test_a_non_float_timeout_refusal_names_the_value() {
    let demo = demo_project();
    let output = door(&[&demo, "--timeout", "abc"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr_text(&output),
        refusal("ostensible: error: argument --timeout: invalid float value abc")
    );
}

#[test]
fn test_a_boolean_flag_with_a_value_refuses_naming_the_flag() {
    let demo = demo_project();
    let output = door(&[&demo, "--json=x"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr_text(&output),
        refusal("ostensible: error: argument --json: ignored explicit argument x")
    );
}

#[test]
fn test_a_missing_project_refusal_names_the_cause() {
    let output = door(&[]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr_text(&output),
        refusal("ostensible: error: the project argument is required")
    );
}

#[test]
fn test_an_extra_positional_refusal_names_the_token() {
    let demo = demo_project();
    let output = door(&[&demo, "extra"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr_text(&output),
        refusal("ostensible: error: unrecognized argument extra")
    );
}

#[test]
fn test_the_first_refusal_cause_in_token_order_stands() {
    let demo = demo_project();
    let output = door(&[&demo, "--bogus", "--timeout"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr_text(&output),
        refusal("ostensible: error: unrecognized argument --bogus")
    );
}
