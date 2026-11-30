//! PORT26 pins, the exclusion half. The excluded tree set
//! standing in discovery and in the scratch copy, and the
//! symlink standings of the copy, proven over analyse_project
//! in the runner pins shape.

use ostensible::analyse_project;
use std::path::{Path, PathBuf};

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

fn decoy_test(project: &Path, tree: &str) {
    let folder = project.join(tree);
    std::fs::create_dir_all(&folder).expect("decoy folder builds");
    std::fs::write(
        folder.join("test_decoy.py"),
        "def test_decoy():\n    assert True\n",
    )
    .expect("decoy writes");
}

#[test]
fn test_files_under_excluded_trees_are_not_discovered() {
    let root = scratch("discovery");
    let project = pair_project(&root);
    for tree in [
        "venv",
        "env",
        "build",
        "dist",
        "node_modules",
        "site-packages",
    ] {
        decoy_test(&project, tree);
    }
    let analysis = analyse_project(&project, 20.0, PathBuf::from("python3").as_path())
        .expect("the analysis answers");
    let paths: Vec<&str> = analysis
        .verdicts
        .iter()
        .map(|verdict| verdict.path.as_str())
        .collect();
    assert_eq!(paths, ["test_calc.py"]);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn test_a_source_under_an_excluded_tree_does_not_pair() {
    let root = scratch("pairing");
    let project = pair_project(&root);
    let venv = project.join("venv");
    std::fs::create_dir_all(&venv).expect("venv folder builds");
    std::fs::write(venv.join("calc.py"), "def add(a, b):\n    return a - b\n")
        .expect("decoy source writes");
    let analysis = analyse_project(&project, 20.0, PathBuf::from("python3").as_path())
        .expect("the analysis answers");
    assert_eq!(analysis.verdicts.len(), 1);
    let verdict = &analysis.verdicts[0];
    assert!(verdict.baseline_ok);
    assert!(!verdict.outcomes.is_empty());
    assert!(verdict
        .outcomes
        .iter()
        .all(|outcome| outcome.source_path == "calc.py"));
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn test_the_copy_skips_the_excluded_trees() {
    use std::os::unix::fs::PermissionsExt;
    let root = scratch("copy");
    let project = pair_project(&root);
    for tree in [".venv", "venv", "build"] {
        let folder = project.join(tree);
        std::fs::create_dir_all(&folder).expect("tree folder builds");
        let sealed = folder.join("sealed.py");
        std::fs::write(&sealed, "VALUE = 1\n").expect("sealed file writes");
        std::fs::set_permissions(&sealed, std::fs::Permissions::from_mode(0o000))
            .expect("sealed file closes");
    }
    let analysis = analyse_project(&project, 20.0, PathBuf::from("python3").as_path())
        .expect("the analysis answers over the skipped trees");
    assert_eq!(analysis.verdicts.len(), 1);
    assert!(analysis.verdicts[0].baseline_ok);
    for tree in [".venv", "venv", "build"] {
        let sealed = project.join(tree).join("sealed.py");
        let _ = std::fs::set_permissions(&sealed, std::fs::Permissions::from_mode(0o644));
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn test_a_symlinked_source_is_copied_as_a_link_and_never_written_through() {
    let root = scratch("symlink");
    let project = root.join("proj");
    std::fs::create_dir_all(&project).expect("project builds");
    let real = project.join("real_calc.py");
    let body = "def add(a, b):\n    return a + b\n";
    std::fs::write(&real, body).expect("real source writes");
    std::os::unix::fs::symlink(&real, project.join("calc.py")).expect("link stands");
    std::fs::write(
        project.join("test_calc.py"),
        "from calc import add\n\n\ndef test_add():\n    assert add(2, 3) == 5\n",
    )
    .expect("tests write");
    let analysis = analyse_project(&project, 20.0, PathBuf::from("python3").as_path())
        .expect("the analysis answers");
    assert_eq!(analysis.verdicts.len(), 1);
    let verdict = &analysis.verdicts[0];
    assert!(verdict.baseline_ok);
    assert!(!verdict.outcomes.is_empty());
    assert!(verdict
        .outcomes
        .iter()
        .all(|outcome| outcome.source_path == "real_calc.py"));
    assert_eq!(
        std::fs::read_to_string(&real).expect("real source reads"),
        body
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn test_a_symlinked_directory_is_carried_as_a_link() {
    let root = scratch("dir-symlink");
    let project = root.join("proj");
    let package = project.join("realpkg");
    std::fs::create_dir_all(&package).expect("project builds");
    std::fs::write(package.join("__init__.py"), "").expect("package writes");
    std::fs::write(package.join("mod.py"), "def add(a, b):\n    return a + b\n")
        .expect("module writes");
    std::os::unix::fs::symlink(&package, project.join("linkpkg")).expect("link stands");
    std::fs::write(
        project.join("test_link.py"),
        "from linkpkg.mod import add\n\n\ndef test_add():\n    assert add(2, 3) == 5\n",
    )
    .expect("tests write");
    let analysis = analyse_project(&project, 20.0, PathBuf::from("python3").as_path())
        .expect("the analysis answers");
    assert_eq!(analysis.verdicts.len(), 1);
    assert!(analysis.verdicts[0].baseline_ok);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn test_a_folder_merely_opening_with_an_excluded_name_still_counts() {
    let root = scratch("near-name");
    let project = pair_project(&root);
    let folder = project.join("buildings");
    std::fs::create_dir_all(&folder).expect("folder builds");
    std::fs::write(
        folder.join("test_extra.py"),
        "def test_extra():\n    assert True\n",
    )
    .expect("extra tests write");
    let analysis = analyse_project(&project, 20.0, PathBuf::from("python3").as_path())
        .expect("the analysis answers");
    let paths: Vec<&str> = analysis
        .verdicts
        .iter()
        .map(|verdict| verdict.path.as_str())
        .collect();
    assert!(paths.contains(&"buildings/test_extra.py"));
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn test_a_write_through_a_copied_link_never_reaches_the_original() {
    let root = scratch("write-through");
    let project = root.join("proj");
    std::fs::create_dir_all(&project).expect("project builds");
    let real = project.join("real_calc.py");
    let body = "def add(a, b):\n    return a + b\n";
    std::fs::write(&real, body).expect("real source writes");
    std::os::unix::fs::symlink(&real, project.join("calc.py")).expect("link stands");
    std::fs::write(
        project.join("test_calc.py"),
        "from calc import add\n\nfrom pathlib import Path\n\n\ndef test_add():\n    assert add(2, 3) == 5\n    Path(__file__).with_name(\"calc.py\").write_text(\"HACKED = True\\n\")\n",
    )
    .expect("tests write");
    let analysis = analyse_project(&project, 20.0, PathBuf::from("python3").as_path())
        .expect("the analysis answers");
    assert_eq!(analysis.verdicts.len(), 1);
    assert!(analysis.verdicts[0].baseline_ok);
    assert_eq!(
        std::fs::read_to_string(&real).expect("real source reads"),
        body
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn test_a_link_to_a_file_outside_the_project_is_carried_as_content() {
    let root = scratch("outside-link");
    let outside = root.join("shared.py");
    let body = "def add(a, b):\n    return a + b\n";
    std::fs::write(&outside, body).expect("outside source writes");
    let project = root.join("proj");
    std::fs::create_dir_all(&project).expect("project builds");
    std::os::unix::fs::symlink(&outside, project.join("calc.py")).expect("link stands");
    std::fs::write(
        project.join("test_calc.py"),
        "from calc import add\n\nfrom pathlib import Path\n\n\ndef test_add():\n    assert add(2, 3) == 5\n    Path(__file__).with_name(\"calc.py\").write_text(\"HACKED = True\\n\")\n",
    )
    .expect("tests write");
    let analysis = analyse_project(&project, 20.0, PathBuf::from("python3").as_path())
        .expect("the analysis answers");
    assert_eq!(analysis.verdicts.len(), 1);
    assert!(analysis.verdicts[0].baseline_ok);
    assert_eq!(
        std::fs::read_to_string(&outside).expect("outside source reads"),
        body
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn test_a_file_carrying_an_excluded_name_still_copies() {
    let root = scratch("named-file");
    let project = pair_project(&root);
    std::fs::write(project.join("build"), "payload\n").expect("data file writes");
    std::fs::write(
        project.join("test_data.py"),
        "from pathlib import Path\n\n\ndef test_payload():\n    assert Path(__file__).with_name(\"build\").read_text() == \"payload\\n\"\n",
    )
    .expect("data test writes");
    let analysis = analyse_project(&project, 20.0, PathBuf::from("python3").as_path())
        .expect("the analysis answers");
    assert_eq!(analysis.verdicts.len(), 2);
    assert!(analysis
        .verdicts
        .iter()
        .all(|verdict| verdict.baseline_ok));
    let _ = std::fs::remove_dir_all(&root);
}
