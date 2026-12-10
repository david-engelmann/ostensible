//! PORT28 pins. The README stands brought to the surface the
//! binary now stands on, proven against the README text itself,
//! the binary's USAGE string, and the pinned report format.

use std::path::PathBuf;

use ostensible::cli::USAGE;

fn readme() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("README.md");
    std::fs::read_to_string(path).expect("the README reads")
}

fn section(text: &str, header: &str) -> String {
    let start = text
        .find(header)
        .unwrap_or_else(|| panic!("the {header} section stands"));
    let rest = &text[start + header.len()..];
    let end = rest.find("\n## ").unwrap_or(rest.len());
    rest[..end].to_string()
}

#[test]
fn test_the_readme_usage_line_is_the_binarys_usage() {
    let text = readme();
    let running = section(&text, "## Running it");
    assert!(
        running.lines().any(|line| line.trim() == USAGE),
        "the Running it block carries the binary's usage line"
    );
}

#[test]
fn test_the_readme_states_the_check_exit_standing() {
    let text = readme();
    let running = section(&text, "## Running it");
    assert!(
        running.contains(
            "exits at one where the report carries a static finding or a decorative candidate"
        ),
        "the Running it prose states the check exit standing"
    );
}

#[test]
fn test_the_how_it_works_section_stands() {
    let text = readme();
    assert!(
        text.contains("\n## How It Works\n"),
        "the How It Works section stands"
    );
}

#[test]
fn test_the_cli_reference_names_every_flag() {
    let text = readme();
    let reference = section(&text, "## CLI Reference");
    for flag in [
        "--help",
        "--json",
        "--timeout",
        "--budget",
        "--python",
        "--changed",
        "--file",
        "--pytest-arg",
        "--check",
        "--version",
        "-V",
        // Mechanical consequence of PORT29, PORT30-4, and PORT31 adding --jobs, --completions, and launch flags.
        "--jobs",
        "--completions",
    ] {
        assert!(reference.contains(flag), "the CLI Reference names {flag}");
    }
}

#[test]
fn test_the_cli_reference_states_the_refusal_standing() {
    let text = readme();
    let reference = section(&text, "## CLI Reference");
    assert!(
        reference.contains("exits at two"),
        "the CLI Reference states the refusal exit standing"
    );
}

#[test]
fn test_the_schema_section_names_the_format_and_the_full_statement() {
    let text = readme();
    let schema = section(&text, "## Schema");
    assert!(
        schema.contains("ostensible-report/3"),
        "the Schema section names the pinned format"
    );
    assert!(
        schema.contains("docs/FORMATS.md"),
        "the Schema section points at the full statement"
    );
}

#[test]
fn test_the_status_section_names_the_format_and_carries_no_403() {
    let text = readme();
    let status = section(&text, "## Status");
    assert!(
        status.contains("ostensible-report/3"),
        "the Status section names the pinned format"
    );
    assert!(
        !status.contains("403"),
        "the Status section carries none of the 2026-10-31 text"
    );
}

#[test]
fn test_the_cli_reference_states_the_check_exit_rule() {
    let text = readme();
    let reference = section(&text, "## CLI Reference");
    assert!(
        reference.contains(
            "exits at one where the report carries a static finding or a decorative candidate"
        ),
        "the CLI Reference states the check exit rule"
    );
}

#[test]
fn test_the_how_it_works_states_the_decorative_and_empty_readings() {
    let text = readme();
    let how = section(&text, "## How It Works");
    assert!(
        how.contains("is named a decorative candidate"),
        "How It Works states the decorative reading"
    );
    assert!(
        how.contains("reads as having no applicable mutants"),
        "How It Works states the empty reading"
    );
}

#[test]
fn test_the_schema_section_names_the_field_sets() {
    let text = readme();
    let schema = section(&text, "## Schema");
    for field_set in ["static findings", "verdicts", "collection settings"] {
        assert!(
            schema.contains(field_set),
            "the Schema section names {field_set}"
        );
    }
}
