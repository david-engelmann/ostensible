//! PORT35 pins: the __test__ standings below and beside the
//! class level. The module standing, the function standing,
//! the method standing in a plain class and in a TestCase
//! class, and the class and method standings spelled from the
//! module body, proven over analyse_project and the built
//! binary, with the guard standings the grounding states.
//! Verdicts are read through the report dict in the form
//! PORT33-6 sets, never through the model's fields, so a
//! failure on the contract head is the selector's standing
//! and not a failure to compile.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use ostensible::analyse_project;
use ostensible::inspect_source_str;
use ostensible::jsonvalue::JsonValue;
use ostensible::model::Analysis;

static COUNTER: AtomicU32 = AtomicU32::new(0);

const CALC: &str = "def step(x):\n    return x + 1\n";

fn scratch(slug: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let root = std::env::temp_dir().join(format!(
        "ostensible-port35-{}-{n}-{slug}",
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

/// Stage a project of one paired source and one test file
/// carrying the given body, and return the project path.
fn pair_project(root: &Path, slug: &str, test_body: &str) -> PathBuf {
    let proj = root.join(slug);
    fs::create_dir_all(&proj).expect("project stands");
    fs::write(proj.join("calc.py"), CALC).expect("paired source writes");
    fs::write(proj.join("test_calc.py"), test_body).expect("test file writes");
    proj
}

/// Read one file's verdict through the report dict, as
/// PORT33-6 charges. The pairs of the verdict object stand
/// returned, and the accessors below read them by key.
fn verdict_pairs(analysis: &Analysis, path: &str) -> Vec<(String, JsonValue)> {
    let JsonValue::Object(pairs) = analysis.to_dict() else {
        panic!("the report dict is an object");
    };
    for (key, value) in &pairs {
        if key != "verdicts" {
            continue;
        }
        let JsonValue::List(items) = value else {
            panic!("the verdicts stand as a list");
        };
        for item in items {
            let JsonValue::Object(fields) = item else {
                panic!("a verdict stands as an object");
            };
            let named = fields.iter().any(|(field, standing)| {
                field == "path" && matches!(standing, JsonValue::Str(text) if text == path)
            });
            if named {
                return fields.clone();
            }
        }
    }
    panic!("a verdict stands for {path}");
}

fn dict_str(pairs: &[(String, JsonValue)], key: &str) -> String {
    for (field, standing) in pairs {
        if field == key {
            if let JsonValue::Str(text) = standing {
                return text.clone();
            }
        }
    }
    panic!("the verdict carries {key} as a string");
}

fn dict_bool(pairs: &[(String, JsonValue)], key: &str) -> bool {
    for (field, standing) in pairs {
        if field == key {
            if let JsonValue::Bool(flag) = standing {
                return *flag;
            }
        }
    }
    panic!("the verdict carries {key} as a bool");
}

fn dict_str_list(pairs: &[(String, JsonValue)], key: &str) -> Vec<String> {
    for (field, standing) in pairs {
        if field == key {
            if let JsonValue::List(items) = standing {
                return items
                    .iter()
                    .map(|item| match item {
                        JsonValue::Str(text) => text.clone(),
                        _ => panic!("the list carries strings"),
                    })
                    .collect();
            }
        }
    }
    panic!("the verdict carries {key} as a list");
}

/// The verdict's functions as name and status pairs, read
/// through the dict in standing order.
fn dict_functions(pairs: &[(String, JsonValue)]) -> Vec<(String, String)> {
    for (field, standing) in pairs {
        if field == "functions" {
            if let JsonValue::List(items) = standing {
                return items
                    .iter()
                    .map(|item| {
                        let JsonValue::Object(fields) = item else {
                            panic!("a function verdict stands as an object");
                        };
                        (dict_str(fields, "name"), dict_str(fields, "status"))
                    })
                    .collect();
            }
        }
    }
    panic!("the verdict carries functions as a list");
}

/// The standing of a file the selector reads at no tests,
/// asserted whole.
fn assert_no_tests(pairs: &[(String, JsonValue)]) {
    assert_eq!(dict_str(pairs, "status"), "no_applicable_mutants");
    assert!(dict_bool(pairs, "no_tests"));
    assert!(!dict_bool(pairs, "partial_selection"));
    assert_eq!(dict_str_list(pairs, "test_functions"), Vec::<String>::new());
    assert_eq!(dict_functions(pairs), Vec::<(String, String)>::new());
}

#[test]
fn test_module_assignment_reads_the_file_at_no_tests() {
    let root = scratch("module");
    let proj = pair_project(
        &root,
        "proj",
        "__test__ = False\n\nfrom calc import step\n\n\ndef test_step():\n    assert step(2) == 3\n",
    );
    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("the analysis answers over the deselected module");
    let pairs = verdict_pairs(&analysis, "test_calc.py");
    assert_no_tests(&pairs);

    let proj_text = proj.display().to_string();
    let (code, out, _) = door(&[&proj_text]);
    let _ = fs::remove_dir_all(&root);
    assert_eq!(code, 0);
    assert!(
        out.contains("test_calc.py - no_applicable_mutants"),
        "the binary reads the file at no tests: {out}"
    );
    assert!(
        out.contains("this file holds no test pytest could collect"),
        "the binary carries the no tests line: {out}"
    );
}

#[test]
fn test_function_assignment_reads_the_file_at_no_tests() {
    let root = scratch("function");
    let proj = pair_project(
        &root,
        "proj",
        "from calc import step\n\n\ndef test_step():\n    assert step(2) == 3\n\n\ntest_step.__test__ = False\n",
    );
    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("the analysis answers over the deselected function");
    let _ = fs::remove_dir_all(&root);
    let pairs = verdict_pairs(&analysis, "test_calc.py");
    assert_no_tests(&pairs);
}

#[test]
fn test_the_mixed_file_judges_its_live_function_alone() {
    let root = scratch("mixed");
    let proj = pair_project(
        &root,
        "proj",
        "from calc import step\n\n\ndef test_live():\n    assert step(2) == 3\n\n\ndef test_withheld():\n    assert step(2) == 3\n\n\ntest_withheld.__test__ = False\n",
    );
    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("the analysis answers over the mixed file");
    let _ = fs::remove_dir_all(&root);
    let pairs = verdict_pairs(&analysis, "test_calc.py");
    assert_eq!(dict_str(&pairs, "status"), "can_fail");
    assert!(!dict_bool(&pairs, "no_tests"));
    assert!(!dict_bool(&pairs, "partial_selection"));
    assert_eq!(dict_str_list(&pairs, "test_functions"), ["test_live"]);
    assert_eq!(
        dict_functions(&pairs),
        [("test_live".to_string(), "can_fail".to_string())]
    );
}

#[test]
fn test_method_assignment_in_a_plain_class_yields_the_standing_method_alone() {
    let root = scratch("method-plain");
    let proj = pair_project(
        &root,
        "proj",
        "from calc import step\n\n\nclass TestSteps:\n    def test_step(self):\n        assert step(2) == 3\n\n    def test_other(self):\n        assert step(3) == 4\n\n    test_other.__test__ = False\n",
    );
    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("the analysis answers over the plain class");
    let _ = fs::remove_dir_all(&root);
    let pairs = verdict_pairs(&analysis, "test_calc.py");
    assert_eq!(dict_str(&pairs, "status"), "can_fail");
    assert!(!dict_bool(&pairs, "partial_selection"));
    assert_eq!(
        dict_str_list(&pairs, "test_functions"),
        ["TestSteps::test_step"]
    );
    assert_eq!(
        dict_functions(&pairs),
        [("TestSteps::test_step".to_string(), "can_fail".to_string())]
    );
}

#[test]
fn test_method_assignment_in_a_test_case_yields_the_standing_method_alone() {
    let root = scratch("method-testcase");
    let proj = pair_project(
        &root,
        "proj",
        "import unittest\n\nfrom calc import step\n\n\nclass TestSteps(unittest.TestCase):\n    def test_step(self):\n        assert step(2) == 3\n\n    def test_other(self):\n        assert step(3) == 4\n\n    test_other.__test__ = False\n",
    );
    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("the analysis answers over the test case class");
    let _ = fs::remove_dir_all(&root);
    let pairs = verdict_pairs(&analysis, "test_calc.py");
    assert_eq!(dict_str(&pairs, "status"), "can_fail");
    assert!(!dict_bool(&pairs, "partial_selection"));
    assert_eq!(
        dict_str_list(&pairs, "test_functions"),
        ["TestSteps::test_step"]
    );
    assert_eq!(
        dict_functions(&pairs),
        [("TestSteps::test_step".to_string(), "can_fail".to_string())]
    );
}

#[test]
fn test_class_assignment_from_the_module_body_yields_no_methods() {
    let root = scratch("class-outside");
    let proj = pair_project(
        &root,
        "proj",
        "from calc import step\n\n\nclass TestSteps:\n    def test_step(self):\n        assert step(2) == 3\n\n\nTestSteps.__test__ = False\n",
    );
    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("the analysis answers over the deselected class");
    let _ = fs::remove_dir_all(&root);
    let pairs = verdict_pairs(&analysis, "test_calc.py");
    assert_no_tests(&pairs);
}

#[test]
fn test_method_assignment_from_the_module_body_withholds_the_method() {
    let root = scratch("method-outside");
    let proj = pair_project(
        &root,
        "proj",
        "from calc import step\n\n\nclass TestSteps:\n    def test_step(self):\n        assert step(2) == 3\n\n    def test_other(self):\n        assert step(3) == 4\n\n\nTestSteps.test_other.__test__ = False\n",
    );
    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("the analysis answers over the class named from outside");
    let _ = fs::remove_dir_all(&root);
    let pairs = verdict_pairs(&analysis, "test_calc.py");
    assert_eq!(dict_str(&pairs, "status"), "can_fail");
    assert!(!dict_bool(&pairs, "partial_selection"));
    assert_eq!(
        dict_str_list(&pairs, "test_functions"),
        ["TestSteps::test_step"]
    );
    assert_eq!(
        dict_functions(&pairs),
        [("TestSteps::test_step".to_string(), "can_fail".to_string())]
    );
}

#[test]
fn test_a_function_redefined_after_its_assignment_stands_judged() {
    let root = scratch("redefined");
    let proj = pair_project(
        &root,
        "proj",
        "from calc import step\n\n\ndef test_step():\n    assert step(2) == 3\n\n\ntest_step.__test__ = False\n\n\ndef test_step():\n    assert step(2) == 3\n",
    );
    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("the analysis answers over the redefined function");
    let _ = fs::remove_dir_all(&root);
    let pairs = verdict_pairs(&analysis, "test_calc.py");
    assert_eq!(dict_str(&pairs, "status"), "can_fail");
    assert!(!dict_bool(&pairs, "partial_selection"));
    assert_eq!(dict_str_list(&pairs, "test_functions"), ["test_step"]);
    assert_eq!(
        dict_functions(&pairs),
        [("test_step".to_string(), "can_fail".to_string())]
    );
}

#[test]
fn test_a_true_assignment_after_a_false_one_restores_the_function() {
    let root = scratch("restored");
    let proj = pair_project(
        &root,
        "proj",
        "from calc import step\n\n\ndef test_step():\n    assert step(2) == 3\n\n\ntest_step.__test__ = False\ntest_step.__test__ = True\n",
    );
    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("the analysis answers over the restored function");
    let _ = fs::remove_dir_all(&root);
    let pairs = verdict_pairs(&analysis, "test_calc.py");
    assert_eq!(dict_str(&pairs, "status"), "can_fail");
    assert!(!dict_bool(&pairs, "partial_selection"));
    assert_eq!(dict_str_list(&pairs, "test_functions"), ["test_step"]);
    assert_eq!(
        dict_functions(&pairs),
        [("test_step".to_string(), "can_fail".to_string())]
    );
}

#[test]
fn test_an_assignment_on_a_name_holding_no_test_leaves_the_test_judged() {
    let root = scratch("stranger");
    let proj = root.join("proj");
    fs::create_dir_all(&proj).expect("project stands");
    fs::write(
        proj.join("test_solo.py"),
        "def helper():\n    return 1\n\n\ndef test_a():\n    assert helper() == 1\n\n\nhelper.__test__ = False\n",
    )
    .expect("test file writes");
    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("the analysis answers over the stranger assignment");
    let _ = fs::remove_dir_all(&root);
    let pairs = verdict_pairs(&analysis, "test_solo.py");
    assert!(!dict_bool(&pairs, "no_tests"));
    assert!(!dict_bool(&pairs, "partial_selection"));
    assert_eq!(dict_str_list(&pairs, "test_functions"), ["test_a"]);
    assert_eq!(
        dict_functions(&pairs),
        [("test_a".to_string(), "no_applicable_mutants".to_string())]
    );
}

#[test]
fn test_the_constant_zero_on_a_function_still_reads_baseline_failed() {
    let root = scratch("zero");
    let proj = pair_project(
        &root,
        "proj",
        "from calc import step\n\n\ndef test_step():\n    assert step(2) == 3\n\n\ntest_step.__test__ = 0\n",
    );
    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("the analysis answers over the zero assignment");
    let _ = fs::remove_dir_all(&root);
    let pairs = verdict_pairs(&analysis, "test_calc.py");
    assert_eq!(dict_str(&pairs, "status"), "baseline_failed");
    assert_eq!(
        dict_functions(&pairs),
        [("test_step".to_string(), "baseline_failed".to_string())]
    );
}

#[test]
fn test_an_assignment_under_a_conditional_still_reads_baseline_failed() {
    let root = scratch("conditional");
    let proj = pair_project(
        &root,
        "proj",
        "from calc import step\n\n\ndef test_step():\n    assert step(2) == 3\n\n\nif True:\n    test_step.__test__ = False\n",
    );
    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("the analysis answers over the conditional assignment");
    let _ = fs::remove_dir_all(&root);
    let pairs = verdict_pairs(&analysis, "test_calc.py");
    assert_eq!(dict_str(&pairs, "status"), "baseline_failed");
    assert_eq!(
        dict_functions(&pairs),
        [("test_step".to_string(), "baseline_failed".to_string())]
    );
}

#[test]
fn test_an_annotated_assignment_still_reads_baseline_failed() {
    let root = scratch("annotated");
    let proj = pair_project(
        &root,
        "proj",
        "from calc import step\n\n\ndef test_step():\n    assert step(2) == 3\n\n\ntest_step.__test__: bool = False\n",
    );
    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("the analysis answers over the annotated assignment");
    let _ = fs::remove_dir_all(&root);
    let pairs = verdict_pairs(&analysis, "test_calc.py");
    assert_eq!(dict_str(&pairs, "status"), "baseline_failed");
    assert_eq!(
        dict_functions(&pairs),
        [("test_step".to_string(), "baseline_failed".to_string())]
    );
}

#[test]
fn test_a_class_body_assignment_reads_at_no_tests_as_it_stands_today() {
    let root = scratch("class-body");
    let proj = pair_project(
        &root,
        "proj",
        "from calc import step\n\n\nclass TestSteps:\n    __test__ = False\n\n    def test_step(self):\n        assert step(2) == 3\n",
    );
    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("the analysis answers over the class body assignment");
    let _ = fs::remove_dir_all(&root);
    let pairs = verdict_pairs(&analysis, "test_calc.py");
    assert_no_tests(&pairs);
}

#[test]
fn test_a_withheld_function_still_earns_its_constant_assert_finding() {
    let inspection = inspect_source_str(
        "def test_a():\n    assert True\n\n\ntest_a.__test__ = False\n",
        "test_a.py",
        "",
        &[],
        None,
    );
    let finding = inspection
        .static_findings
        .iter()
        .find(|finding| finding.kind == "constant_assert")
        .expect("the withheld function earns its constant finding");
    assert_eq!(finding.path, "test_a.py");
    assert_eq!(finding.line, 2);
}

#[test]
fn test_demo_reports_stay_byte_identical_under_port35() {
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
fn test_a_module_true_assignment_after_a_false_one_restores_the_file() {
    let root = scratch("module-restored");
    let proj = pair_project(
        &root,
        "proj",
        "__test__ = False\n__test__ = True\n\nfrom calc import step\n\n\ndef test_step():\n    assert step(2) == 3\n",
    );
    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("the analysis answers over the restored module");
    let _ = fs::remove_dir_all(&root);
    let pairs = verdict_pairs(&analysis, "test_calc.py");
    assert_eq!(dict_str(&pairs, "status"), "can_fail");
    assert!(!dict_bool(&pairs, "no_tests"));
    assert!(!dict_bool(&pairs, "partial_selection"));
    assert_eq!(dict_str_list(&pairs, "test_functions"), ["test_step"]);
    assert_eq!(
        dict_functions(&pairs),
        [("test_step".to_string(), "can_fail".to_string())]
    );
}

#[test]
fn test_a_module_false_assignment_after_a_true_one_reads_the_file_at_no_tests() {
    let root = scratch("module-last-false");
    let proj = pair_project(
        &root,
        "proj",
        "__test__ = True\n__test__ = False\n\nfrom calc import step\n\n\ndef test_step():\n    assert step(2) == 3\n",
    );
    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("the analysis answers over the module whose last word is false");
    let _ = fs::remove_dir_all(&root);
    let pairs = verdict_pairs(&analysis, "test_calc.py");
    assert_no_tests(&pairs);
}

#[test]
fn test_a_subclass_of_a_class_withheld_from_outside_yields_no_methods() {
    let root = scratch("subclass-outside");
    let proj = pair_project(
        &root,
        "proj",
        "from calc import step\n\n\nclass TestBase:\n    def test_base(self):\n        assert step(2) == 3\n\n\nclass TestSub(TestBase):\n    def test_sub(self):\n        assert step(2) == 3\n\n\nTestBase.__test__ = False\n",
    );
    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("the analysis answers over the subclass of the withheld class");
    let _ = fs::remove_dir_all(&root);
    let pairs = verdict_pairs(&analysis, "test_calc.py");
    assert_no_tests(&pairs);
}

#[test]
fn test_a_subclass_of_a_body_deselected_class_yields_no_methods() {
    let root = scratch("subclass-body");
    let proj = pair_project(
        &root,
        "proj",
        "from calc import step\n\n\nclass TestBase:\n    __test__ = False\n\n    def test_base(self):\n        assert step(2) == 3\n\n\nclass TestSub(TestBase):\n    def test_sub(self):\n        assert step(2) == 3\n",
    );
    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("the analysis answers over the subclass of the deselected class");
    let _ = fs::remove_dir_all(&root);
    let pairs = verdict_pairs(&analysis, "test_calc.py");
    assert_no_tests(&pairs);
}

#[test]
fn test_a_subclass_restoring_true_in_its_body_over_a_deselected_base_stands_judged() {
    let root = scratch("subclass-restored");
    let proj = pair_project(
        &root,
        "proj",
        "from calc import step\n\n\nclass TestBase:\n    __test__ = False\n\n    def test_base(self):\n        assert step(2) == 3\n\n\nclass TestSub(TestBase):\n    __test__ = True\n\n    def test_sub(self):\n        assert step(2) == 3\n",
    );
    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("the analysis answers over the restoring subclass");
    let _ = fs::remove_dir_all(&root);
    let pairs = verdict_pairs(&analysis, "test_calc.py");
    assert_eq!(dict_str(&pairs, "status"), "can_fail");
    assert!(!dict_bool(&pairs, "no_tests"));
    assert!(!dict_bool(&pairs, "partial_selection"));
    assert_eq!(
        dict_str_list(&pairs, "test_functions"),
        ["TestSub::test_sub", "TestSub::test_base"]
    );
    assert_eq!(
        dict_functions(&pairs),
        [
            ("TestSub::test_sub".to_string(), "can_fail".to_string()),
            ("TestSub::test_base".to_string(), "can_fail".to_string())
        ]
    );
}

#[test]
fn test_a_subclass_of_a_body_deselected_base_restored_from_outside_stands_judged() {
    let root = scratch("subclass-base-restored");
    let proj = pair_project(
        &root,
        "proj",
        "from calc import step\n\n\nclass TestBase:\n    __test__ = False\n\n    def test_base(self):\n        assert step(2) == 3\n\n\nclass TestSub(TestBase):\n    def test_sub(self):\n        assert step(2) == 3\n\n\nTestBase.__test__ = True\n",
    );
    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("the analysis answers over the subclass of the restored base");
    let _ = fs::remove_dir_all(&root);
    let pairs = verdict_pairs(&analysis, "test_calc.py");
    assert_eq!(dict_str(&pairs, "status"), "can_fail");
    assert!(!dict_bool(&pairs, "no_tests"));
    assert!(!dict_bool(&pairs, "partial_selection"));
    assert_eq!(
        dict_str_list(&pairs, "test_functions"),
        ["TestSub::test_sub", "TestSub::test_base"]
    );
    assert_eq!(
        dict_functions(&pairs),
        [
            ("TestSub::test_sub".to_string(), "can_fail".to_string()),
            ("TestSub::test_base".to_string(), "can_fail".to_string())
        ]
    );
}

#[test]
fn test_a_live_function_beside_a_deselected_class_family_reads_no_partial_selection() {
    let root = scratch("mixed-deselected-family");
    let proj = pair_project(
        &root,
        "proj",
        "from calc import step\n\n\ndef test_step():\n    assert step(2) == 3\n\n\nclass TestBase:\n    __test__ = False\n\n    def test_base(self):\n        assert step(2) == 3\n\n\nclass TestSub(TestBase):\n    def test_sub(self):\n        assert step(2) == 3\n",
    );
    let analysis = analyse_project(&proj, 20.0, Path::new("python3"))
        .expect("the analysis answers over the mixed file");
    let _ = fs::remove_dir_all(&root);
    let pairs = verdict_pairs(&analysis, "test_calc.py");
    assert_eq!(dict_str(&pairs, "status"), "can_fail");
    assert!(!dict_bool(&pairs, "no_tests"));
    assert!(!dict_bool(&pairs, "partial_selection"));
    assert_eq!(dict_str_list(&pairs, "test_functions"), ["test_step"]);
    assert_eq!(
        dict_functions(&pairs),
        [("test_step".to_string(), "can_fail".to_string())]
    );
}
