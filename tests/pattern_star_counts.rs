//! The pins of PORT36, two starred names in one sequence
//! pattern, over synthetic sources the suite writes
//! itself. The twelve refusing pins drive the scan over a
//! test case class carrying a flaggable constant
//! assertion beside the refused shape, and fail on the
//! head this slice's contract stands on, where the parser
//! reads the file whole and the scan reports the finding.
//! The nine standing pins hold the boundaries PORT36-4
//! states, on both heads, the parenthesis and bare
//! spellings refusing at the grammar as they refuse on
//! the contract head, and the two demo reports
//! regenerating byte identical. One of the nine, the
//! pin for one starred name in each of two nested
//! sequences, stands added on CodeRabbit's review of
//! the built head, the nested form of the per sequence
//! standing standing otherwise unpinned.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use ostensible::pyscan::scan_source;

const UNPARSEABLE: &str = "the source does not parse under the port's reading";

fn wrap(helper: &str) -> String {
    format!(
        "import unittest\n\n\n{helper}\n\nclass TestRepeat(unittest.TestCase):\n    def test_repeat(self):\n        self.assertTrue(True)\n"
    )
}

fn refusal(source: &str) -> String {
    scan_source(source, "test_case.py", None, None)
        .expect_err("the scan refuses")
        .message
}

fn stands(source: &str) {
    let found = scan_source(source, "test_case.py", None, None).expect("the scan reads");
    assert_eq!(found.len(), 1, "the constant finding stands: {found:?}");
    assert_eq!(found[0].kind, "constant_assert");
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

#[test]
fn test_two_starred_names_in_a_bracketed_sequence_refuse_the_scan() {
    let source = wrap("def helper(value):\n    match value:\n        case [*a, *b]:\n            return a\n    return None\n");
    assert_eq!(refusal(&source), UNPARSEABLE);
}

#[test]
fn test_a_wildcard_star_counts_toward_the_two_in_a_sequence() {
    let source = wrap("def helper(value):\n    match value:\n        case [*_, *a]:\n            return a\n    return None\n");
    assert_eq!(refusal(&source), UNPARSEABLE);
}

#[test]
fn test_three_starred_names_in_a_sequence_refuse_the_scan() {
    let source = wrap("def helper(value):\n    match value:\n        case [*a, *b, *c]:\n            return a\n    return None\n");
    assert_eq!(refusal(&source), UNPARSEABLE);
}

#[test]
fn test_two_starred_names_in_a_nested_sequence_refuse_the_scan() {
    let source = wrap("def helper(value):\n    match value:\n        case [[*a, *b], c]:\n            return c\n    return None\n");
    assert_eq!(refusal(&source), UNPARSEABLE);
}

#[test]
fn test_two_starred_names_in_a_sequence_standing_as_a_mapping_value_refuse_the_scan() {
    let source = wrap("def helper(value):\n    match value:\n        case {0: [*a, *b]}:\n            return a\n    return None\n");
    assert_eq!(refusal(&source), UNPARSEABLE);
}

#[test]
fn test_two_starred_names_in_a_sequence_standing_as_a_class_keyword_subpattern_refuse_the_scan() {
    let source = wrap("def helper(value):\n    match value:\n        case Point(pos=[*a, *b]):\n            return a\n    return None\n");
    assert_eq!(refusal(&source), UNPARSEABLE);
}

#[test]
fn test_two_starred_names_in_a_sequence_standing_as_a_class_positional_subpattern_refuse_the_scan()
{
    let source = wrap("def helper(value):\n    match value:\n        case Point([*a, *b]):\n            return a\n    return None\n");
    assert_eq!(refusal(&source), UNPARSEABLE);
}

#[test]
fn test_two_starred_names_in_a_sequence_wrapped_by_an_as_name_refuse_the_scan() {
    let source = wrap("def helper(value):\n    match value:\n        case [*a, *b] as whole:\n            return whole\n    return None\n");
    assert_eq!(refusal(&source), UNPARSEABLE);
}

#[test]
fn test_two_starred_names_in_one_alternative_of_an_agreeing_alternation_refuse_the_scan() {
    let source = wrap("def helper(value):\n    match value:\n        case [*a, *b] | [a, b]:\n            return a\n    return None\n");
    assert_eq!(refusal(&source), UNPARSEABLE);
}

#[test]
fn test_two_starred_names_in_a_bracketed_sequence_nested_in_a_parenthesized_sequence_refuse_the_scan(
) {
    let source = wrap("def helper(value):\n    match value:\n        case ([*a, *b], c):\n            return c\n    return None\n");
    assert_eq!(refusal(&source), UNPARSEABLE);
}

#[test]
fn test_two_starred_names_in_a_second_case_behind_a_clean_first_refuse_the_scan() {
    let source = wrap("def helper(value):\n    match value:\n        case [*a]:\n            return a\n        case [*b, *c]:\n            return b\n    return None\n");
    assert_eq!(refusal(&source), UNPARSEABLE);
}

#[test]
fn test_two_starred_names_standing_beside_values_in_a_sequence_refuse_the_scan() {
    let source = wrap("def helper(value):\n    match value:\n        case [0, *a, 1, *b]:\n            return a\n    return None\n");
    assert_eq!(refusal(&source), UNPARSEABLE);
}

#[test]
fn test_one_starred_name_in_a_sequence_stands() {
    let source = wrap("def helper(value):\n    match value:\n        case [*a, b]:\n            return b\n    return None\n");
    stands(&source);
}

#[test]
fn test_one_starred_name_in_each_of_two_sibling_sequences_stands() {
    let source = wrap("def helper(value):\n    match value:\n        case [[*a], [*b]]:\n            return a\n    return None\n");
    stands(&source);
}

#[test]
fn test_one_starred_name_in_each_of_two_nested_sequences_stands() {
    let source = wrap("def helper(value):\n    match value:\n        case [*a, [*b]]:\n            return a\n    return None\n");
    stands(&source);
}

#[test]
fn test_one_starred_name_in_each_alternative_of_an_alternation_stands() {
    let source = wrap("def helper(value):\n    match value:\n        case [*a, b] | [a, *b]:\n            return a\n    return None\n");
    stands(&source);
}

#[test]
fn test_one_starred_name_in_each_of_two_cases_stands() {
    let source = wrap("def helper(value):\n    match value:\n        case [*a]:\n            return a\n        case [*b]:\n            return b\n    return None\n");
    stands(&source);
}

#[test]
fn test_a_mapping_rest_standing_beside_a_one_star_sequence_value_stands() {
    let source = wrap("def helper(value):\n    match value:\n        case {0: [*a], **rest}:\n            return rest\n    return None\n");
    stands(&source);
}

#[test]
fn test_a_starred_name_in_a_parenthesized_sequence_refuses_at_the_grammar() {
    let source = wrap("def helper(value):\n    match value:\n        case (a, *b):\n            return b\n    return None\n");
    assert_eq!(refusal(&source), UNPARSEABLE);
}

#[test]
fn test_a_bare_sequence_standing_as_a_whole_pattern_refuses_at_the_grammar() {
    let source = wrap("def helper(value):\n    match value:\n        case *a, *b:\n            return a\n    return None\n");
    assert_eq!(refusal(&source), UNPARSEABLE);
}

#[test]
fn test_demo_reports_stay_byte_identical_under_port36() {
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
