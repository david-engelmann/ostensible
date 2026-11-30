//! PORT25 pins. The standings of the drained run: a loud
//! failing baseline reads failed and not timed out, a loud
//! mutant run reads killed and not timed out, and a quiet
//! failing baseline guards the outcome standing.

use ostensible::analyse_project;
use std::path::{Path, PathBuf};
use std::time::Instant;

fn scratch(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "ostensible-port25-pins-{}-{name}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("pin scratch builds");
    root
}

fn write(project: &Path, name: &str, text: &str) {
    std::fs::write(project.join(name), text).expect("fixture writes");
}

#[test]
fn a_loud_failing_baseline_reads_failed_not_timed_out() {
    let root = scratch("loud-baseline");
    let project = root.join("proj");
    std::fs::create_dir_all(&project).expect("project builds");
    write(&project, "calc.py", "def add(a, b):\n    return a + b\n");
    write(
        &project,
        "test_calc.py",
        "from calc import add\n\n\ndef test_add():\n    print(\"x\" * 300000)\n    assert add(2, 3) == 6\n",
    );
    let started = Instant::now();
    let analysis = analyse_project(&project, 15.0, PathBuf::from("python3").as_path())
        .expect("the analysis answers");
    assert!(
        started.elapsed().as_secs() < 15,
        "the analysis returned inside its timeout"
    );
    assert_eq!(analysis.verdicts.len(), 1);
    let file = &analysis.verdicts[0];
    assert_eq!(file.functions.len(), 1);
    let function = &file.functions[0];
    assert!(
        !function.baseline_timed_out,
        "the loud baseline did not time out"
    );
    assert_eq!(function.status(), "baseline_failed");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_loud_mutant_run_reads_killed_not_timed_out() {
    let root = scratch("loud-mutant");
    let project = root.join("proj");
    std::fs::create_dir_all(&project).expect("project builds");
    write(&project, "ident.py", "def ident(x):\n    return x\n");
    write(
        &project,
        "test_ident.py",
        "from ident import ident\n\n\ndef test_ident():\n    print(\"x\" * 300000)\n    assert ident(3) == 3\n",
    );
    let analysis = analyse_project(&project, 15.0, PathBuf::from("python3").as_path())
        .expect("the analysis answers");
    assert_eq!(analysis.verdicts.len(), 1);
    let file = &analysis.verdicts[0];
    assert_eq!(file.functions.len(), 1);
    let function = &file.functions[0];
    assert!(function.baseline_ok, "the loud baseline passed");
    assert!(
        !function.baseline_timed_out,
        "the loud baseline did not time out"
    );
    assert_eq!(function.status(), "can_fail");
    assert!(!function.outcomes.is_empty(), "a mutant ran");
    assert!(
        function
            .outcomes
            .iter()
            .all(|outcome| outcome.killed && !outcome.timed_out),
        "every mutant stands killed and none timed out"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_quiet_failing_baseline_reads_failed_on_both_heads() {
    let root = scratch("quiet-baseline");
    let project = root.join("proj");
    std::fs::create_dir_all(&project).expect("project builds");
    write(&project, "calc.py", "def add(a, b):\n    return a + b\n");
    write(
        &project,
        "test_calc.py",
        "from calc import add\n\n\ndef test_add():\n    assert add(2, 3) == 6\n",
    );
    let analysis = analyse_project(&project, 15.0, PathBuf::from("python3").as_path())
        .expect("the analysis answers");
    assert_eq!(analysis.verdicts.len(), 1);
    let file = &analysis.verdicts[0];
    assert_eq!(file.functions.len(), 1);
    let function = &file.functions[0];
    assert!(
        !function.baseline_timed_out,
        "the quiet baseline did not time out"
    );
    assert_eq!(function.status(), "baseline_failed");
    let _ = std::fs::remove_dir_all(&root);
}
