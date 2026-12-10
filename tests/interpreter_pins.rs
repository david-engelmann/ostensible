//! PORT26 pins, the interpreter half. The door's --python flag,
//! the resolution across the flag, the project virtualenv,
//! VIRTUAL_ENV and python3, and the pre-flight probe that
//! refuses where the chosen interpreter cannot import pytest,
//! proven over the built binary.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn door(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ostensible"))
        .args(args)
        .env_remove("VIRTUAL_ENV")
        .output()
        .expect("the door runs")
}

fn door_with_env(args: &[&str], virtual_env: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ostensible"))
        .args(args)
        .env("VIRTUAL_ENV", virtual_env)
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
        "ostensible-port26-pins-{}-{name}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("pin scratch builds");
    root
}

fn pair_project(root: &Path) -> PathBuf {
    let project = root.join("proj");
    std::fs::create_dir_all(&project).expect("project builds");
    std::fs::write(
        project.join("calc.py"),
        "def add(a, b):\n    return a + b\n",
    )
    .expect("source writes");
    std::fs::write(
        project.join("test_calc.py"),
        "from calc import add\n\n\ndef test_add():\n    assert add(2, 3) == 5\n",
    )
    .expect("tests write");
    project
}

#[cfg(unix)]
fn failing_interpreter(at: &Path) {
    std::fs::create_dir_all(at.parent().expect("the interpreter has a parent"))
        .expect("interpreter folder builds");
    std::fs::write(at, "#!/bin/sh\nexit 1\n").expect("interpreter writes");
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(at, std::fs::Permissions::from_mode(0o755))
        .expect("interpreter stands executable");
}

fn stderr_text(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr is text")
}

fn stdout_text(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout is text")
}

#[test]
fn test_the_python_flag_names_the_interpreter() {
    let demo = demo_project();
    let plain = door(&[&demo]);
    assert_eq!(plain.status.code(), Some(0));
    let flagged = door(&["--python", "python3", &demo]);
    assert_eq!(flagged.status.code(), Some(0));
    assert_eq!(stdout_text(&flagged), stdout_text(&plain));
}

#[test]
fn test_the_equals_form_and_abbreviation_name_the_interpreter() {
    let demo = demo_project();
    // Mechanical consequence of PORT31-5 adding --pytest-arg alongside --python:
    // --py is now ambiguous, so carry to --pyth.
    let output = door(&["--pyth=python3", &demo]);
    assert_eq!(output.status.code(), Some(0));
    assert!(!stdout_text(&output).is_empty());
}

#[cfg(unix)]
#[test]
fn test_the_python_flag_refuses_an_interpreter_without_pytest() {
    let root = scratch("probe");
    let fake = root.join("fake-python");
    failing_interpreter(&fake);
    let demo = demo_project();
    let output = door(&["--python", fake.to_str().expect("path is text"), &demo]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stdout_text(&output).is_empty());
    assert!(stderr_text(&output).contains(&format!(
        "pytest is not available to the chosen interpreter - {}",
        fake.display()
    )));
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn test_the_project_virtualenv_is_preferred_over_the_global() {
    let root = scratch("venv-preference");
    let project = pair_project(&root);
    let venv_python = project.join(".venv").join("bin").join("python3");
    failing_interpreter(&venv_python);
    let output = door(&[project.to_str().expect("path is text")]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr_text(&output).contains(&format!(
        "pytest is not available to the chosen interpreter - {}",
        venv_python.display()
    )));
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn test_a_standing_project_virtualenv_runs() {
    let root = scratch("venv-standing");
    let project = pair_project(&root);
    let real = Command::new("python3")
        .args(["-c", "import sys; print(sys.executable)"])
        .output()
        .expect("python3 answers");
    let real = String::from_utf8(real.stdout)
        .expect("the answer is text")
        .trim()
        .to_string();
    let bin = project.join(".venv").join("bin");
    std::fs::create_dir_all(&bin).expect("venv folder builds");
    std::os::unix::fs::symlink(&real, bin.join("python3")).expect("venv interpreter stands");
    let output = door(&[project.to_str().expect("path is text")]);
    assert_eq!(output.status.code(), Some(0));
    assert!(!stdout_text(&output).is_empty());
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn test_virtual_env_is_preferred_over_the_global() {
    let root = scratch("virtual-env-preference");
    let project = pair_project(&root);
    let fake_env = root.join("fakeenv");
    let env_python = fake_env.join("bin").join("python3");
    failing_interpreter(&env_python);
    let output = door_with_env(&[project.to_str().expect("path is text")], &fake_env);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr_text(&output).contains(&format!(
        "pytest is not available to the chosen interpreter - {}",
        env_python.display()
    )));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn test_virtual_env_without_a_standing_interpreter_falls_through() {
    let root = scratch("virtual-env-fallthrough");
    let project = pair_project(&root);
    let empty_env = root.join("emptyenv");
    std::fs::create_dir_all(&empty_env).expect("env folder builds");
    let output = door_with_env(&[project.to_str().expect("path is text")], &empty_env);
    assert_eq!(output.status.code(), Some(0));
    assert!(!stdout_text(&output).is_empty());
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn test_the_python_flag_beats_the_project_virtualenv() {
    let root = scratch("flag-beats-venv");
    let project = pair_project(&root);
    let venv_python = project.join(".venv").join("bin").join("python3");
    failing_interpreter(&venv_python);
    let output = door(&[
        "--python",
        "python3",
        project.to_str().expect("path is text"),
    ]);
    assert_eq!(output.status.code(), Some(0));
    assert!(!stdout_text(&output).is_empty());
    let _ = std::fs::remove_dir_all(&root);
}
