//! PORT34 pins: the skipped files record in discovery order
//! for every name. The record's final ordering compares the
//! native paths discovery returns, so a set aside file whose
//! name is not valid UTF-8 stands in discovery order beside
//! another set aside file, the display spelling standing as
//! the record's identity all the same, and the two exclusions
//! amendment the first to PORT33 states stand guarded.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use ostensible::analyse_project;
use ostensible::jsonvalue::JsonValue;
use ostensible::model::Analysis;

static COUNTER: AtomicU32 = AtomicU32::new(0);

const PARSER: &str = "the parser refuses the file";
const BROKEN_TEST: &str = "def test_bad(:\n    assert True\n";

fn scratch(slug: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let root = std::env::temp_dir().join(format!(
        "ostensible-port34-{}-{n}-{slug}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("scratch directory stands");
    root
}

/// Read the skipped files record through the report dict, as
/// PORT33-6 charges, never through the model's field. A dict
/// carrying no skipped_files key reads as no record.
fn skipped_entries(analysis: &Analysis) -> Option<Vec<(String, String)>> {
    let JsonValue::Object(pairs) = analysis.to_dict() else {
        return None;
    };
    for (key, value) in &pairs {
        if key != "skipped_files" {
            continue;
        }
        let JsonValue::List(items) = value else {
            return None;
        };
        let mut entries = Vec::new();
        for item in items {
            let JsonValue::Object(fields) = item else {
                return None;
            };
            let mut path = None;
            let mut reason = None;
            for (field, standing) in fields {
                if field == "path" {
                    if let JsonValue::Str(text) = standing {
                        path = Some(text.clone());
                    }
                }
                if field == "reason" {
                    if let JsonValue::Str(text) = standing {
                        reason = Some(text.clone());
                    }
                }
            }
            entries.push((path?, reason?));
        }
        return Some(entries);
    }
    None
}

fn valid_pair(proj: &Path) {
    fs::write(proj.join("calc.py"), "def step(x):\n    return x + 1\n").expect("valid source");
    fs::write(
        proj.join("test_calc.py"),
        "from calc import step\n\n\ndef test_step():\n    assert step(2) == 3\n",
    )
    .expect("valid test");
}

fn pairs(entries: &[(&str, &str)]) -> Vec<(String, String)> {
    entries
        .iter()
        .map(|(path, reason)| (path.to_string(), reason.to_string()))
        .collect()
}

#[cfg(target_os = "linux")]
#[test]
fn test_record_stands_in_discovery_order_over_non_utf8_file_names() {
    use std::os::unix::ffi::OsStrExt;
    let root = scratch("file-names");
    let proj = root.join("proj");
    fs::create_dir_all(&proj).expect("project stands");
    valid_pair(&proj);
    fs::write(
        proj.join(std::ffi::OsStr::from_bytes(b"test_a\x80.py")),
        BROKEN_TEST,
    )
    .expect("raw byte test writes");
    fs::write(proj.join("test_a\u{E000}.py"), BROKEN_TEST).expect("private use test writes");

    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("analysis completes beside both refused files");
    let rendered = ostensible::report::to_text(&analysis);
    let _ = fs::remove_dir_all(&root);
    assert_eq!(analysis.verdicts.len(), 1);
    assert!(analysis.verdicts[0].baseline_ok);
    assert_eq!(
        skipped_entries(&analysis),
        Some(pairs(&[
            ("test_a\u{FFFD}.py", PARSER),
            ("test_a\u{E000}.py", PARSER),
        ]))
    );
    let raw_line = "skipped file - test_a\u{FFFD}.py - the parser refuses the file";
    let use_line = "skipped file - test_a\u{E000}.py - the parser refuses the file";
    let raw_standing = rendered.find(raw_line).expect("raw byte line stands");
    let use_standing = rendered.find(use_line).expect("private use line stands");
    assert!(
        raw_standing < use_standing,
        "text render carries the record in discovery order: {rendered}"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn test_record_stands_in_discovery_order_across_non_utf8_directory_names() {
    use std::os::unix::ffi::OsStrExt;
    let root = scratch("dir-names");
    let proj = root.join("proj");
    fs::create_dir_all(&proj).expect("project stands");
    valid_pair(&proj);
    let raw_dir = proj.join(std::ffi::OsStr::from_bytes(b"d\x80"));
    fs::create_dir_all(&raw_dir).expect("raw byte folder stands");
    fs::write(raw_dir.join("test_broken.py"), BROKEN_TEST).expect("raw byte folder test writes");
    let use_dir = proj.join("d\u{E000}");
    fs::create_dir_all(&use_dir).expect("private use folder stands");
    fs::write(use_dir.join("test_broken.py"), BROKEN_TEST).expect("private use folder test writes");

    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("analysis completes beside both refused files");
    let _ = fs::remove_dir_all(&root);
    assert_eq!(analysis.verdicts.len(), 1);
    assert!(analysis.verdicts[0].baseline_ok);
    assert_eq!(
        skipped_entries(&analysis),
        Some(pairs(&[
            ("d\u{FFFD}/test_broken.py", PARSER),
            ("d\u{E000}/test_broken.py", PARSER),
        ]))
    );
}

#[cfg(target_os = "linux")]
#[test]
fn test_names_sharing_one_display_spelling_stand_as_one_entry() {
    use std::os::unix::ffi::OsStrExt;
    let root = scratch("collision");
    let proj = root.join("proj");
    fs::create_dir_all(&proj).expect("project stands");
    valid_pair(&proj);
    fs::write(
        proj.join(std::ffi::OsStr::from_bytes(b"test_c\x80.py")),
        BROKEN_TEST,
    )
    .expect("raw byte test writes");
    fs::write(proj.join("test_c\u{FFFD}.py"), BROKEN_TEST).expect("replacement name test writes");

    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("analysis completes beside both refused files");
    let _ = fs::remove_dir_all(&root);
    assert_eq!(analysis.verdicts.len(), 1);
    assert!(analysis.verdicts[0].baseline_ok);
    assert_eq!(
        skipped_entries(&analysis),
        Some(pairs(&[("test_c\u{FFFD}.py", PARSER)]))
    );
}

#[test]
fn test_unparseable_conftest_stands_unrecorded_and_supplies_no_fixture() {
    let root = scratch("conftest-absence");
    let proj = root.join("proj");
    fs::create_dir_all(&proj).expect("project stands");
    fs::write(
        proj.join("conftest.py"),
        "import pytest\n\n\n@pytest.fixture\ndef lucky():\n    return 7\n\ndef broken(:\n    pass\n",
    )
    .expect("broken conftest writes");
    fs::write(
        proj.join("test_plain.py"),
        "def test_plain():\n    assert 1 + 1 == 2\n",
    )
    .expect("plain test writes");
    fs::write(
        proj.join("test_uses.py"),
        "def test_uses(lucky):\n    assert lucky == 7\n",
    )
    .expect("fixture test writes");

    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("analysis completes beside the unparseable conftest");
    let _ = fs::remove_dir_all(&root);
    assert_eq!(skipped_entries(&analysis), None);
    assert_eq!(analysis.verdicts.len(), 2);
    let plain = analysis
        .verdicts
        .iter()
        .find(|verdict| verdict.path == "test_plain.py")
        .expect("the plain file stands judged");
    assert_eq!(plain.status(), "baseline_failed");
    let uses = analysis
        .verdicts
        .iter()
        .find(|verdict| verdict.path == "test_uses.py")
        .expect("the fixture file stands judged");
    assert_eq!(uses.status(), "baseline_failed");
    assert!(!uses.baseline_ok);
}

#[test]
fn test_broken_paired_source_stands_unrecorded_behind_its_failed_baseline() {
    let root = scratch("paired-absence");
    let proj = root.join("proj");
    fs::create_dir_all(&proj).expect("project stands");
    fs::write(proj.join("widget.py"), "def oops(:\n    pass\n").expect("broken source writes");
    fs::write(
        proj.join("test_widget.py"),
        "from widget import oops\n\n\ndef test_widget():\n    assert oops is not None\n",
    )
    .expect("importing test writes");

    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("analysis completes beside the broken source");
    let _ = fs::remove_dir_all(&root);
    assert_eq!(analysis.verdicts.len(), 1);
    assert_eq!(analysis.verdicts[0].path, "test_widget.py");
    assert_eq!(analysis.verdicts[0].status(), "baseline_failed");
    assert!(!analysis.verdicts[0].baseline_ok);
    assert_eq!(skipped_entries(&analysis), None);
}
