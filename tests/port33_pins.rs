//! PORT33 pins: the skipped files record. Every file the
//! analysis sets aside under PORT30-3 stands recorded in the
//! report dict and the text render, with its project relative
//! path and the cause that set it aside, and a project that
//! sets nothing aside carries no record at all.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use ostensible::jsonvalue::JsonValue;
use ostensible::model::Analysis;
use ostensible::{analyse_project, analyse_project_with_jobs};

static COUNTER: AtomicU32 = AtomicU32::new(0);

const DECODE: &str = "the file does not decode as UTF-8";
const PARSER: &str = "the parser refuses the file";
const SCANNER: &str = "the scanner refuses the file";

fn scratch(slug: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let root = std::env::temp_dir().join(format!(
        "ostensible-port33-{}-{n}-{slug}",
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

fn deep_expression() -> String {
    ["1"; 345].join(" + ")
}

fn deep_conftest() -> String {
    format!(
        "import pytest\nfrom unittest.mock import Mock\n\n@pytest.fixture\ndef deep_mock():\n    m = Mock()\n    m.run.return_value = {}\n    return m\n",
        deep_expression()
    )
}

fn deep_test_file() -> String {
    format!(
        "import pytest\nfrom unittest.mock import Mock\n\n@pytest.fixture\ndef deep_mock():\n    m = Mock()\n    m.run.return_value = {}\n    return m\n\ndef test_deep(deep_mock):\n    assert deep_mock is not None\n",
        deep_expression()
    )
}

fn pairs(entries: &[(&str, &str)]) -> Vec<(String, String)> {
    entries
        .iter()
        .map(|(path, reason)| (path.to_string(), reason.to_string()))
        .collect()
}

#[test]
fn test_syntax_broken_test_file_recorded_under_parser_reason() {
    let root = scratch("parser");
    let proj = root.join("proj");
    fs::create_dir_all(&proj).expect("project stands");
    valid_pair(&proj);
    fs::write(
        proj.join("test_broken_syntax.py"),
        "def test_bad(:\n    assert True\n",
    )
    .expect("broken test writes");

    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("valid sibling tests still analyse cleanly");
    assert_eq!(analysis.verdicts.len(), 1);
    assert!(analysis.verdicts[0].baseline_ok);
    assert_eq!(
        skipped_entries(&analysis),
        Some(pairs(&[("test_broken_syntax.py", PARSER)]))
    );

    let (code, stdout, _) = door(&["--json", &proj.display().to_string()]);
    let _ = fs::remove_dir_all(&root);
    assert_eq!(code, 0);
    assert!(
        stdout.contains("\"skipped_files\""),
        "door JSON carries no skipped_files: {stdout}"
    );
    assert!(stdout.contains("\"test_broken_syntax.py\""));
    assert!(stdout.contains("the parser refuses the file"));
}

#[test]
fn test_non_utf8_test_file_recorded_under_decode_reason() {
    let root = scratch("decode");
    let proj = root.join("proj");
    fs::create_dir_all(&proj).expect("project stands");
    valid_pair(&proj);
    fs::write(proj.join("test_bad_utf8.py"), [0xff, 0xfe, 0x00, b'\n'])
        .expect("non-utf8 test writes");

    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("valid sibling tests still analyse cleanly");
    let _ = fs::remove_dir_all(&root);
    assert_eq!(analysis.verdicts.len(), 1);
    assert_eq!(
        skipped_entries(&analysis),
        Some(pairs(&[("test_bad_utf8.py", DECODE)]))
    );
}

#[test]
fn test_scanner_refused_test_file_recorded_under_scanner_reason() {
    let root = scratch("scanner");
    let proj = root.join("proj");
    fs::create_dir_all(&proj).expect("project stands");
    valid_pair(&proj);
    let deep = deep_test_file();
    assert!(
        ostensible::pyscan::scan_source(&deep, "test_deep.py", None, None).is_err(),
        "deep test file must exceed the scanner unparse bound"
    );
    fs::write(proj.join("test_deep.py"), &deep).expect("deep test writes");

    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("valid sibling tests still analyse cleanly");
    let _ = fs::remove_dir_all(&root);
    assert_eq!(analysis.verdicts.len(), 1);
    assert_eq!(
        skipped_entries(&analysis),
        Some(pairs(&[("test_deep.py", SCANNER)]))
    );
}

#[test]
fn test_generation_refused_paired_source_recorded_and_verdict_stands() {
    let root = scratch("generation");
    let proj = root.join("proj");
    fs::create_dir_all(&proj).expect("project stands");
    fs::write(proj.join("widget.py"), "def oops(:\n    pass\n").expect("broken source writes");
    assert!(ostensible::generate_mutants("def oops(:\n    pass\n").is_err());
    fs::write(
        proj.join("test_widget.py"),
        "def test_ok():\n    assert 1 + 1 == 2\n",
    )
    .expect("test writes");

    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("analysis completes beside the refused source");
    let _ = fs::remove_dir_all(&root);
    assert_eq!(analysis.verdicts.len(), 1);
    assert_eq!(analysis.verdicts[0].path, "test_widget.py");
    assert!(analysis.verdicts[0].baseline_ok);
    assert_eq!(
        skipped_entries(&analysis),
        Some(pairs(&[("widget.py", PARSER)]))
    );
}

#[test]
fn test_scanner_refused_conftest_recorded_once_and_analysis_completes() {
    let root = scratch("conftest");
    let proj = root.join("proj");
    fs::create_dir_all(proj.join("pkg")).expect("project stands");
    let conftest = deep_conftest();
    assert!(
        ostensible::pyscan::scan_source(
            "",
            "conftest.py",
            None,
            Some(std::slice::from_ref(&conftest)),
        )
        .is_err(),
        "deep conftest fixture must exceed scanner unparse bound"
    );
    fs::write(proj.join("conftest.py"), &conftest).expect("conftest writes");
    fs::write(
        proj.join("test_a.py"),
        "def test_a():\n    assert 2 + 2 == 4\n",
    )
    .expect("first test writes");
    fs::write(
        proj.join("pkg/test_b.py"),
        "def test_b():\n    assert 3 * 3 == 9\n",
    )
    .expect("second test writes");

    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("analysis completes beside the refused conftest");
    let _ = fs::remove_dir_all(&root);
    assert_eq!(analysis.verdicts.len(), 2);
    assert!(analysis.verdicts.iter().all(|v| v.baseline_ok));
    assert_eq!(
        skipped_entries(&analysis),
        Some(pairs(&[("conftest.py", SCANNER)]))
    );
}

#[test]
fn test_dict_carries_exact_entries_on_mixed_project() {
    let root = scratch("mixed");
    let proj = root.join("proj");
    fs::create_dir_all(&proj).expect("project stands");
    valid_pair(&proj);
    fs::write(proj.join("conftest.py"), deep_conftest()).expect("conftest writes");
    fs::write(
        proj.join("test_broken_syntax.py"),
        "def test_bad(:\n    assert True\n",
    )
    .expect("broken test writes");
    fs::write(proj.join("test_bad_utf8.py"), [0xff, 0xfe, 0x00, b'\n'])
        .expect("non-utf8 test writes");
    fs::write(proj.join("test_deep.py"), deep_test_file()).expect("deep test writes");
    fs::write(proj.join("widget.py"), "def oops(:\n    pass\n").expect("broken source writes");
    fs::write(
        proj.join("test_widget.py"),
        "def test_ok():\n    assert 1 + 1 == 2\n",
    )
    .expect("test writes");

    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("analysis completes over the mixed project");
    let rendered = ostensible::report::to_json(&analysis);
    let _ = fs::remove_dir_all(&root);
    assert_eq!(
        skipped_entries(&analysis),
        Some(pairs(&[
            ("conftest.py", SCANNER),
            ("test_bad_utf8.py", DECODE),
            ("test_broken_syntax.py", PARSER),
            ("test_deep.py", SCANNER),
            ("widget.py", PARSER),
        ]))
    );
    assert!(rendered.contains("\"skipped_files\""));
}

#[test]
fn test_text_render_carries_the_skipped_lines() {
    let root = scratch("text");
    let proj = root.join("proj");
    fs::create_dir_all(&proj).expect("project stands");
    valid_pair(&proj);
    fs::write(
        proj.join("test_broken_syntax.py"),
        "def test_bad(:\n    assert True\n",
    )
    .expect("broken test writes");
    fs::write(proj.join("test_bad_utf8.py"), [0xff, 0xfe, 0x00, b'\n'])
        .expect("non-utf8 test writes");

    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("valid sibling tests still analyse cleanly");
    let rendered = ostensible::report::to_text(&analysis);
    let _ = fs::remove_dir_all(&root);
    assert!(
        rendered.contains("skipped file - test_bad_utf8.py - the file does not decode as UTF-8"),
        "text render carries no decode line: {rendered}"
    );
    assert!(
        rendered.contains("skipped file - test_broken_syntax.py - the parser refuses the file"),
        "text render carries no parser line: {rendered}"
    );
}

#[test]
fn test_record_sorted_and_byte_identical_at_one_and_four_workers() {
    let root = scratch("jobs");
    let proj = root.join("proj");
    fs::create_dir_all(&proj).expect("project stands");
    valid_pair(&proj);
    fs::write(
        proj.join("test_broken_syntax.py"),
        "def test_bad(:\n    assert True\n",
    )
    .expect("broken test writes");
    fs::write(proj.join("test_bad_utf8.py"), [0xff, 0xfe, 0x00, b'\n'])
        .expect("non-utf8 test writes");
    fs::write(proj.join("test_deep.py"), deep_test_file()).expect("deep test writes");
    fs::write(proj.join("widget.py"), "def oops(:\n    pass\n").expect("broken source writes");
    fs::write(
        proj.join("test_widget.py"),
        "def test_ok():\n    assert 1 + 1 == 2\n",
    )
    .expect("test writes");

    let one = analyse_project_with_jobs(&proj, 20.0, Path::new("python3"), 1)
        .expect("one worker analysis completes");
    let four = analyse_project_with_jobs(&proj, 20.0, Path::new("python3"), 4)
        .expect("four worker analysis completes");
    let _ = fs::remove_dir_all(&root);
    assert_eq!(
        ostensible::report::to_json(&one),
        ostensible::report::to_json(&four)
    );
    assert_eq!(
        skipped_entries(&one),
        Some(pairs(&[
            ("test_bad_utf8.py", DECODE),
            ("test_broken_syntax.py", PARSER),
            ("test_deep.py", SCANNER),
            ("widget.py", PARSER),
        ]))
    );
}

#[test]
fn test_clean_project_dict_and_text_carry_no_skipped_record() {
    let root = scratch("clean");
    let proj = root.join("proj");
    fs::create_dir_all(&proj).expect("project stands");
    valid_pair(&proj);

    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("clean project analyses");
    let rendered_text = ostensible::report::to_text(&analysis);
    let rendered_json = ostensible::report::to_json(&analysis);
    let _ = fs::remove_dir_all(&root);
    assert_eq!(skipped_entries(&analysis), None);
    assert!(!rendered_text.contains("skipped file"));
    assert!(!rendered_json.contains("skipped_files"));
}

#[test]
fn test_demo_reports_stay_byte_identical_under_port33() {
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

#[test]
fn test_library_refusals_stand_preserved() {
    assert!(ostensible::pyscan::scan_source("def bad(:\n", "bad.py", None, None).is_err());
    assert!(ostensible::pyselect::selectable_test_items("def bad(:\n", None).is_err());
    assert!(ostensible::generate_mutants("def bad(:\n").is_err());

    let root = scratch("refusals");
    let broken = root.join("bad.py");
    fs::write(&broken, "def bad(:\n").expect("broken file writes");
    assert!(ostensible::pyscan::scan_file(&broken, "bad.py", None, None).is_err());
    let _ = fs::remove_dir_all(&root);
}
