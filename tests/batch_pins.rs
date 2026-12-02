//! PORT29 pins. The jobs door and its refusals, the batched
//! process count read through an interpreter wrapper, the
//! identity of the report at every worker count, the batched
//! mapping of the mixed standings, the silence of a piped run,
//! and the progress lines under a pseudo-terminal.

use ostensible::analyse_project;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn run_door(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ostensible"))
        .args(args)
        .output()
        .expect("the door runs")
}

fn stdout_text(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr_text(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn scratch(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "ostensible-port29-pins-{}-{name}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("pin scratch builds");
    root
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().expect("the file stands in a folder"))
        .expect("the folder builds");
    std::fs::write(path, text).expect("the file writes");
}

/// A project whose three functions all pass against one
/// source carrying several mutants of the fixed panel.
fn grade_project(root: &Path) -> PathBuf {
    let project = root.join("proj");
    write(
        &project.join("grade.py"),
        "def grade(score):\n    if score >= 50:\n        return 1\n    return 0\n",
    );
    write(
        &project.join("test_grade.py"),
        "from grade import grade\n\n\ndef test_high():\n    assert grade(80) == 1\n\n\ndef test_edge():\n    assert grade(50) == 1\n\n\ndef test_low():\n    assert grade(10) == 0\n",
    );
    project
}

/// A project of mixed standings in one file, a function that
/// can fail, one that cannot, and one whose baseline fails.
fn mixed_project(root: &Path) -> PathBuf {
    let project = root.join("proj");
    write(
        &project.join("calc.py"),
        "def add(a, b):\n    return a + b\n",
    );
    write(
        &project.join("test_calc.py"),
        "from calc import add\n\n\ndef test_add():\n    assert add(2, 3) == 5\n\n\ndef test_calls():\n    add(2, 3)\n\n\ndef test_broken():\n    assert add(2, 3) == 6\n",
    );
    project
}

const USAGE_LINE: &str = "usage: ostensible [--json] [--timeout SECONDS] [--python PATH] [--check] [--version] [--jobs N] <project>";

fn refusal_text(cause: &str) -> String {
    format!("{USAGE_LINE}\nostensible: error: {cause}\n")
}

#[test]
fn test_the_jobs_flag_is_accepted() {
    let root = scratch("jobs-accepted");
    let project = grade_project(&root);
    let output = run_door(&["--jobs", "2", project.to_str().expect("path is text")]);
    assert_eq!(output.status.code(), Some(0));
    assert!(stdout_text(&output).contains("test_grade.py"));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn test_the_jobs_flag_resolves_by_unique_prefix() {
    let root = scratch("jobs-prefix");
    let project = grade_project(&root);
    let output = run_door(&["--job", "2", project.to_str().expect("path is text")]);
    assert_eq!(output.status.code(), Some(0));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn test_the_jobs_flag_reads_the_equals_form() {
    let root = scratch("jobs-equals");
    let project = grade_project(&root);
    let output = run_door(&["--jobs=2", project.to_str().expect("path is text")]);
    assert_eq!(output.status.code(), Some(0));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn test_a_jobs_flag_with_no_value_refuses_naming_the_cause() {
    let output = run_door(&["--jobs"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr_text(&output),
        refusal_text("argument --jobs: expected one argument")
    );
}

#[test]
fn test_a_jobs_value_that_is_not_a_number_refuses_naming_the_cause() {
    let root = scratch("jobs-alpha");
    let project = grade_project(&root);
    let output = run_door(&["--jobs", "abc", project.to_str().expect("path is text")]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr_text(&output),
        refusal_text("argument --jobs: invalid integer value abc")
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn test_a_jobs_value_of_zero_refuses_naming_the_cause() {
    let root = scratch("jobs-zero");
    let project = grade_project(&root);
    let output = run_door(&["--jobs", "0", project.to_str().expect("path is text")]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr_text(&output),
        refusal_text("argument --jobs: invalid integer value 0")
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn test_a_negative_jobs_value_refuses_naming_the_cause() {
    let root = scratch("jobs-negative");
    let project = grade_project(&root);
    let output = run_door(&["--jobs", "-1", project.to_str().expect("path is text")]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr_text(&output),
        refusal_text("argument --jobs: invalid integer value -1")
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn test_the_usage_line_names_the_jobs_flag() {
    let output = run_door(&["--help"]);
    assert_eq!(output.status.code(), Some(0));
    assert!(stdout_text(&output).starts_with(USAGE_LINE));
}

#[test]
fn test_the_help_names_the_jobs_option() {
    let output = run_door(&["--help"]);
    assert_eq!(output.status.code(), Some(0));
    assert!(stdout_text(&output).contains(
        "  --jobs N  run the independent runs of the analysis across N worker threads, standing at one where no flag gives it"
    ));
}

#[test]
fn test_the_report_stands_identical_at_every_worker_count() {
    let root = scratch("identity");
    let project = mixed_project(&root);
    let path = project.to_str().expect("path is text");
    let plain = run_door(&[path]);
    let one = run_door(&["--jobs", "1", path]);
    let four = run_door(&["--jobs", "4", path]);
    assert_eq!(plain.status.code(), Some(0));
    assert_eq!(one.status.code(), Some(0));
    assert_eq!(four.status.code(), Some(0));
    assert_eq!(stdout_text(&one), stdout_text(&plain));
    assert_eq!(stdout_text(&four), stdout_text(&plain));
    let plain_json = run_door(&["--json", path]);
    let four_json = run_door(&["--json", "--jobs", "4", path]);
    assert_eq!(stdout_text(&four_json), stdout_text(&plain_json));
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn test_the_batched_run_counts_one_run_per_reading() {
    use std::os::unix::fs::PermissionsExt;
    let root = scratch("count");
    let project = grade_project(&root);
    let log = root.join("invocations.log");
    let wrapper = root.join("wrap_python.sh");
    write(
        &wrapper,
        &format!(
            "#!/bin/sh\necho \"$@\" >> {}\nexec python3 \"$@\"\n",
            log.display()
        ),
    );
    std::fs::set_permissions(&wrapper, std::fs::Permissions::from_mode(0o755))
        .expect("the wrapper stands executable");
    let analysis = analyse_project(&project, 20.0, &wrapper).expect("the analysis answers");
    let mutants = analysis.verdicts[0].outcomes.len();
    assert!(mutants >= 1, "the project carries mutants");
    let logged = std::fs::read_to_string(&log).expect("the wrapper logged its runs");
    let runs = logged
        .lines()
        .filter(|line| line.contains("-m pytest"))
        .count();
    assert_eq!(
        runs,
        1 + mutants,
        "one baseline run and one run per mutant stand against the multiplied count"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn test_the_batched_mapping_reads_the_mixed_standings() {
    let root = scratch("mapping");
    let project = root.join("proj");
    write(
        &project.join("calc.py"),
        "def add(a, b):\n    return a + b\n",
    );
    write(
        &project.join("test_mix.py"),
        "import pytest\n\nfrom calc import add\n\n\ndef test_ok():\n    assert add(2, 3) == 5\n\n\ndef test_bad():\n    assert add(2, 3) == 6\n\n\n@pytest.fixture\ndef broken():\n    raise RuntimeError(\"fixture boom\")\n    yield\n\n\ndef test_error(broken):\n    assert True\n\n\n@pytest.mark.skip(reason=\"not today\")\ndef test_skipped():\n    assert False\n\n\nclass TestGroup:\n    def test_method(self):\n        assert add(1, 1) == 2\n",
    );
    write(
        &project.join("sub").join("test_sub.py"),
        "def test_deep():\n    assert True\n",
    );
    let analysis =
        analyse_project(&project, 20.0, Path::new("python3")).expect("the analysis answers");
    let verdict = analysis
        .verdicts
        .iter()
        .find(|verdict| verdict.path == "test_mix.py")
        .expect("the mixed file stands judged");
    let status_of = |name: &str| {
        verdict
            .functions
            .iter()
            .find(|function| function.name == name)
            .map(|function| function.status())
            .unwrap_or("<absent>")
    };
    assert_eq!(status_of("test_ok"), "can_fail");
    assert_eq!(status_of("test_bad"), "baseline_failed");
    assert_eq!(status_of("test_error"), "baseline_failed");
    assert_eq!(status_of("test_skipped"), "decorative_candidate");
    assert_eq!(status_of("TestGroup::test_method"), "can_fail");
    let deep = analysis
        .verdicts
        .iter()
        .find(|verdict| verdict.path == "sub/test_sub.py")
        .expect("the subdirectory file stands judged");
    assert_eq!(deep.status(), "decorative_candidate");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn test_a_piped_run_carries_no_progress_line() {
    let root = scratch("silence");
    let project = mixed_project(&root);
    let output = run_door(&[project.to_str().expect("path is text")]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stderr_text(&output), "");
    assert!(stdout_text(&output).contains("test_calc.py"));
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn test_progress_lines_stand_where_the_error_stream_is_a_terminal() {
    let root = scratch("terminal");
    let project = grade_project(&root);
    let command = format!("{} {}", env!("CARGO_BIN_EXE_ostensible"), project.display());
    let output = Command::new("script")
        .args(["-qec", &command, "/dev/null"])
        .output()
        .expect("the pseudo-terminal runs");
    let text = stdout_text(&output);
    assert!(
        text.contains("ostensible: baseline 1 of 1"),
        "the baseline progress line stands under the terminal"
    );
    assert!(
        text.contains("ostensible: mutants 1 of "),
        "the mutant progress lines stand under the terminal"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn test_two_slow_items_keep_their_standing_budgets() {
    // The batched deadline stands at the timeout multiplied
    // by the items the run carries. Two items of 2 seconds
    // under a timeout of 3 stand green together only under
    // the multiplied deadline, an unscaled deadline killing
    // the run inside the second item.
    let root = scratch("budgets");
    let project = root.join("proj");
    write(&project.join("slow.py"), "def drift():\n    return 1\n");
    write(
        &project.join("test_slow.py"),
        "import time\n\nfrom slow import drift\n\n\ndef test_first():\n    time.sleep(2)\n    assert drift() == 1\n\n\ndef test_second():\n    time.sleep(2)\n    assert drift() == 1\n",
    );
    let analysis =
        analyse_project(&project, 3.0, Path::new("python3")).expect("the analysis answers");
    let functions = &analysis.verdicts[0].functions;
    assert_eq!(functions.len(), 2);
    for function in functions {
        assert_eq!(function.status(), "can_fail");
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn test_a_timed_out_batch_reads_every_item_timed_out() {
    // The parting PORT29-1 states on its face. A batched run
    // that meets its deadline reads timed out against every
    // item it carries, the quick item beside the hanging one,
    // where the per item reading timed out the hanging item
    // alone, so this pin fails on the base head.
    let root = scratch("batch-timeout");
    let project = root.join("proj");
    write(&project.join("slow.py"), "def drift():\n    return 1\n");
    write(
        &project.join("test_slow.py"),
        "import time\n\nfrom slow import drift\n\n\ndef test_quick():\n    assert drift() == 1\n\n\ndef test_hangs():\n    time.sleep(30)\n    assert drift() == 1\n",
    );
    let analysis =
        analyse_project(&project, 1.0, Path::new("python3")).expect("the analysis answers");
    let functions = &analysis.verdicts[0].functions;
    assert_eq!(functions.len(), 2);
    for function in functions {
        assert_eq!(function.status(), "inconclusive");
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn test_a_hanging_item_reads_inconclusive_under_the_batched_run() {
    let root = scratch("timeout");
    let project = root.join("proj");
    write(&project.join("slow.py"), "def drift():\n    return 1\n");
    write(
        &project.join("test_slow.py"),
        "import time\n\nfrom slow import drift\n\n\ndef test_drift():\n    time.sleep(5)\n    assert drift() == 1\n",
    );
    let analysis =
        analyse_project(&project, 1.0, Path::new("python3")).expect("the analysis answers");
    assert_eq!(analysis.verdicts[0].functions[0].status(), "inconclusive");
    let _ = std::fs::remove_dir_all(&root);
}
