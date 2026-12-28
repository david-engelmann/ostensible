//! Render an analysis as text or as JSON, the port of the Python
//! report module. Both renderings match the Python renderings
//! byte for byte on every recorded case.

use crate::jsonvalue::{dumps_sorted_indented, JsonValue};
use crate::model::{Analysis, FileVerdict, FunctionVerdict, MutantOutcome};

/// Render the analysis as a JSON string.
pub fn to_json(analysis: &Analysis) -> String {
    dumps_sorted_indented(&analysis.to_dict())
}

const SARIF_SCHEMA: &str = "https://json.schemastore.org/sarif-2.1.0.json";
const REPO_URL: &str = "https://github.com/david-engelmann/ostensible";

fn sarif_rule(id: &str, name: &str, short_desc: &str, full_desc: &str) -> JsonValue {
    JsonValue::Object(vec![
        ("id".to_string(), JsonValue::Str(id.to_string())),
        ("name".to_string(), JsonValue::Str(name.to_string())),
        (
            "shortDescription".to_string(),
            JsonValue::Object(vec![(
                "text".to_string(),
                JsonValue::Str(short_desc.to_string()),
            )]),
        ),
        (
            "fullDescription".to_string(),
            JsonValue::Object(vec![(
                "text".to_string(),
                JsonValue::Str(full_desc.to_string()),
            )]),
        ),
        (
            "defaultConfiguration".to_string(),
            JsonValue::Object(vec![(
                "level".to_string(),
                JsonValue::Str("warning".to_string()),
            )]),
        ),
        ("helpUri".to_string(), JsonValue::Str(REPO_URL.to_string())),
    ])
}

/// Render the analysis as a deterministic SARIF 2.1.0 document.
pub fn to_sarif(analysis: &Analysis) -> String {
    let rules = vec![
        sarif_rule(
            "mock_return_value",
            "MockReturnValue",
            "Assertion checks a mock against its configured return value",
            "A test asserts that a mock returns or exposes the exact literal value configured on that mock in the test, a helper, or a conftest fixture.",
        ),
        sarif_rule(
            "self_comparison",
            "SelfComparison",
            "Assertion compares an expression with itself",
            "A test compares the exact same expression on both sides of an equality check, so the assertion passes regardless of the value computed.",
        ),
        sarif_rule(
            "constant_assert",
            "ConstantAssert",
            "Assertion checks a constant truth value",
            "A test asserts a constant true, false, or none condition that cannot react to changes in the code under test.",
        ),
        sarif_rule(
            "tuple_assert",
            "TupleAssert",
            "Assertion checks a non-empty tuple",
            "A test asserts a non-empty tuple literal with no assertion message separator, which always evaluates true in Python.",
        ),
        sarif_rule(
            "always_truthy_assert",
            "AlwaysTruthyAssert",
            "Assertion checks a non-empty constant or container literal",
            "A test asserts a non-empty string, bytes, non-zero numeric literal, ellipsis, or non-empty list, set, or dict literal, which always evaluates true in Python.",
        ),
        sarif_rule(
            "decorative_candidate",
            "DecorativeCandidate",
            "Test stayed green under every applicable mutant",
            "Every mutant applied by the fixed four-operator mutation panel survived against this passing test.",
        ),
    ];

    let mut results: Vec<JsonValue> = Vec::new();
    for finding in &analysis.static_findings {
        results.push(JsonValue::Object(vec![
            (
                "ruleId".to_string(),
                JsonValue::Str(finding.kind.clone()),
            ),
            ("level".to_string(), JsonValue::Str("warning".to_string())),
            (
                "message".to_string(),
                JsonValue::Object(vec![(
                    "text".to_string(),
                    JsonValue::Str(finding.detail.clone()),
                )]),
            ),
            (
                "locations".to_string(),
                JsonValue::List(vec![JsonValue::Object(vec![(
                    "physicalLocation".to_string(),
                    JsonValue::Object(vec![
                        (
                            "artifactLocation".to_string(),
                            JsonValue::Object(vec![(
                                "uri".to_string(),
                                JsonValue::Str(finding.path.clone()),
                            )]),
                        ),
                        (
                            "region".to_string(),
                            JsonValue::Object(vec![(
                                "startLine".to_string(),
                                JsonValue::Int(finding.line.max(1)),
                            )]),
                        ),
                    ]),
                )])]),
            ),
        ]));
    }
    for verdict in &analysis.verdicts {
        if verdict.whole_file {
            if verdict.status() == "decorative_candidate" {
                let count = verdict.survivors().len();
                results.push(JsonValue::Object(vec![
                    (
                        "ruleId".to_string(),
                        JsonValue::Str("decorative_candidate".to_string()),
                    ),
                    ("level".to_string(), JsonValue::Str("warning".to_string())),
                    (
                        "message".to_string(),
                        JsonValue::Object(vec![(
                            "text".to_string(),
                            JsonValue::Str(format!(
                                "decorative candidate - {} stayed green under all {} mutants in the fixed panel",
                                verdict.path, count
                            )),
                        )]),
                    ),
                    (
                        "locations".to_string(),
                        JsonValue::List(vec![JsonValue::Object(vec![(
                            "physicalLocation".to_string(),
                            JsonValue::Object(vec![
                                (
                                    "artifactLocation".to_string(),
                                    JsonValue::Object(vec![(
                                        "uri".to_string(),
                                        JsonValue::Str(verdict.path.clone()),
                                    )]),
                                ),
                                (
                                    "region".to_string(),
                                    JsonValue::Object(vec![(
                                        "startLine".to_string(),
                                        JsonValue::Int(1),
                                    )]),
                                ),
                            ]),
                        )])]),
                    ),
                ]));
            }
            continue;
        }
        for function in &verdict.functions {
            if function.status() == "decorative_candidate" {
                let count = function.survivors().len();
                results.push(JsonValue::Object(vec![
                    (
                        "ruleId".to_string(),
                        JsonValue::Str("decorative_candidate".to_string()),
                    ),
                    ("level".to_string(), JsonValue::Str("warning".to_string())),
                    (
                        "message".to_string(),
                        JsonValue::Object(vec![(
                            "text".to_string(),
                            JsonValue::Str(format!(
                                "decorative candidate - {}::{} stayed green under all {} mutants in the fixed panel",
                                verdict.path, function.name, count
                            )),
                        )]),
                    ),
                    (
                        "locations".to_string(),
                        JsonValue::List(vec![JsonValue::Object(vec![(
                            "physicalLocation".to_string(),
                            JsonValue::Object(vec![
                                (
                                    "artifactLocation".to_string(),
                                    JsonValue::Object(vec![(
                                        "uri".to_string(),
                                        JsonValue::Str(verdict.path.clone()),
                                    )]),
                                ),
                                (
                                    "region".to_string(),
                                    JsonValue::Object(vec![(
                                        "startLine".to_string(),
                                        JsonValue::Int(1),
                                    )]),
                                ),
                            ]),
                        )])]),
                    ),
                ]));
            }
        }
    }

    let doc = JsonValue::Object(vec![
        (
            "$schema".to_string(),
            JsonValue::Str(SARIF_SCHEMA.to_string()),
        ),
        ("version".to_string(), JsonValue::Str("2.1.0".to_string())),
        (
            "runs".to_string(),
            JsonValue::List(vec![JsonValue::Object(vec![
                (
                    "tool".to_string(),
                    JsonValue::Object(vec![(
                        "driver".to_string(),
                        JsonValue::Object(vec![
                            ("name".to_string(), JsonValue::Str("ostensible".to_string())),
                            (
                                "version".to_string(),
                                JsonValue::Str(env!("CARGO_PKG_VERSION").to_string()),
                            ),
                            (
                                "informationUri".to_string(),
                                JsonValue::Str(REPO_URL.to_string()),
                            ),
                            ("rules".to_string(), JsonValue::List(rules)),
                        ]),
                    )]),
                ),
                ("results".to_string(), JsonValue::List(results)),
            ])]),
        ),
    ]);
    dumps_sorted_indented(&doc)
}

fn mutant_lines(outcomes: &[&MutantOutcome], indent: &str, lines: &mut Vec<String>) {
    for outcome in outcomes {
        let mutant = &outcome.mutant;
        lines.push(format!(
            "{}mutant that walked through - {} - {} at line {} - {}",
            indent, outcome.source_path, mutant.kind, mutant.line, mutant.detail
        ));
    }
}

fn function_lines(function: &FunctionVerdict, lines: &mut Vec<String>) {
    lines.push(format!(
        "  function - {} - {}",
        function.name,
        function.status()
    ));
    match function.status() {
        "baseline_failed" => {
            lines.push(
                "    the unmutated run of this function already fails so it is not judged decorative"
                    .to_string(),
            );
        }
        "no_applicable_mutants" => {
            lines.push("    no mutant in the fixed panel applied to this function".to_string());
        }
        "decorative_candidate" => {
            lines.push(
                "    decorative candidate - this function stayed green under every applicable mutant in the fixed panel"
                    .to_string(),
            );
            mutant_lines(&function.survivors(), "    ", lines);
        }
        _ => {
            let survivors = function.survivors();
            let killed = function.outcomes.len() - survivors.len();
            lines.push(format!(
                "    this function turned red under {} of {} mutants in the fixed panel",
                killed,
                function.outcomes.len()
            ));
            mutant_lines(&survivors, "    ", lines);
        }
    }
}

fn verdict_lines(verdict: &FileVerdict, lines: &mut Vec<String>) {
    lines.push(format!("{} - {}", verdict.path, verdict.status()));
    for function in &verdict.functions {
        function_lines(function, lines);
    }
    if verdict.partial_selection {
        lines.push(
            "  this file holds test shaped definitions the selector does not name, and the verdict covers the named items only"
                .to_string(),
        );
    }
    if verdict.no_tests {
        lines.push(
            "  this file holds no test pytest could collect, so no mutant in the panel has a test to be judged by"
                .to_string(),
        );
    }
    if verdict.status() == "baseline_failed" {
        lines.push(
            "  the unmutated run already fails so this file is not judged decorative".to_string(),
        );
    } else if verdict.status() == "inconclusive"
        && verdict.inconclusive_reason.as_deref() == Some("budget_exhausted")
    {
        lines.push("  inconclusive - budget exhausted before this file finished".to_string());
    } else if verdict.outcomes.is_empty() {
        lines.push("  no mutant in the fixed panel applied".to_string());
    } else if verdict.status() == "decorative_candidate" {
        lines.push(
            "  decorative candidate - every judged function in this file stayed green under every applicable mutant in the fixed panel"
                .to_string(),
        );
    } else {
        let survivors = verdict.survivors();
        let killed = verdict.outcomes.len() - survivors.len();
        lines.push(format!(
            "  this file turned red under {} of {} mutants in the fixed panel",
            killed,
            verdict.outcomes.len()
        ));
    }
}

/// Render the analysis as a human readable text report.
pub fn to_text(analysis: &Analysis) -> String {
    to_text_inner(analysis, false)
}

/// Render a static-only analysis as a human readable text report.
pub fn to_text_static_only(analysis: &Analysis) -> String {
    to_text_inner(analysis, true)
}

fn to_text_inner(analysis: &Analysis, static_only: bool) -> String {
    let mut lines: Vec<String> = Vec::new();
    lines.push("ostensible report".to_string());
    lines.push(format!("project - {}", analysis.project));
    lines.push("schema - ostensible-report/3".to_string());
    if static_only {
        lines.push("mode - static only".to_string());
    }
    if !analysis.collection_settings.is_empty() {
        let parts: Vec<String> = analysis
            .collection_settings
            .iter()
            .map(|(key, patterns)| format!("{} {}", key, patterns.join(" ")))
            .collect();
        lines.push(format!("collection settings - {}", parts.join(", ")));
        if let Some(source) = &analysis.settings_source {
            lines.push(format!("collection settings source - {}", source));
        }
    }
    for skipped in &analysis.skipped_files {
        lines.push(format!(
            "skipped file - {} - {}",
            skipped.path, skipped.reason
        ));
    }
    if let Some(base) = &analysis.scope_base {
        match &analysis.scope_base_sha {
            Some(sha) => lines.push(format!("scope base - {base} ({sha})")),
            None => lines.push(format!("scope base - {base}")),
        }
    }
    if !analysis.scope_files.is_empty() {
        lines.push(format!("scope files - {}", analysis.scope_files.join(", ")));
    }
    if analysis.budget_exhausted {
        if let Some(secs) = analysis.budget_seconds {
            lines.push(format!(
                "budget - exhausted after {}s, unjudged files marked inconclusive",
                secs
            ));
        }
    }
    lines.push(String::new());
    lines.push("static findings".to_string());
    if analysis.static_findings.is_empty() {
        lines.push("none".to_string());
    }
    for finding in &analysis.static_findings {
        lines.push(format!(
            "{} line {} - {} - {}",
            finding.path, finding.line, finding.kind, finding.detail
        ));
    }
    lines.push(String::new());
    lines.push("test file verdicts".to_string());
    if static_only && analysis.verdicts.is_empty() {
        lines.push("skipped in static-only mode".to_string());
    } else if analysis.verdicts.is_empty() {
        lines.push("no test files found".to_string());
    }
    for verdict in &analysis.verdicts {
        verdict_lines(verdict, &mut lines);
    }
    lines.push(String::new());
    lines.push(
        "A surviving mutant is evidence about this fixed panel only. It does not prove a test is worthless and a killed mutant does not prove a test is strong."
            .to_string(),
    );
    lines.join("\n") + "\n"
}
