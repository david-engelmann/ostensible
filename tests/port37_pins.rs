//! Discriminating synthetic pins for PORT37: static-only mode,
//! --format text|json|sarif, tuple_assert, always_truthy_assert,
//! and the three Python 3.12 parser parity fixes.

use std::path::PathBuf;
use std::process::Command;

use ostensible::completions;
use ostensible::model::{
    Analysis, FileVerdict, FunctionVerdict, Mutant, MutantOutcome, StaticFinding,
};
use ostensible::pyparse::parse_module;
use ostensible::pyscan::scan_source;
use ostensible::report::to_sarif;

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_ostensible"))
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ostensible-port37-{name}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn port37_1_static_only_skips_pytest_and_matches_across_jobs() {
    let root = temp_dir("static-jobs");
    std::fs::write(
        root.join("test_alpha.py"),
        "def test_t():\n    assert (1 == 2, 'oops')\n",
    )
    .unwrap();
    std::fs::write(
        root.join("test_beta.py"),
        "def test_b():\n    assert 'always'\n",
    )
    .unwrap();
    std::fs::write(
        root.join("test_clean.py"),
        "def test_c(x):\n    assert x == 1\n",
    )
    .unwrap();

    let out1 = Command::new(bin())
        .args([
            "--static-only",
            "--python",
            "/nonexistent/python3",
            "--jobs",
            "1",
            "--json",
        ])
        .arg(&root)
        .output()
        .unwrap();
    assert_eq!(
        out1.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out1.stderr)
    );
    let json1 = String::from_utf8(out1.stdout).unwrap();

    let out4 = Command::new(bin())
        .args([
            "--static-only",
            "--python",
            "/nonexistent/python3",
            "--jobs",
            "4",
            "--format",
            "json",
        ])
        .arg(&root)
        .output()
        .unwrap();
    assert_eq!(out4.status.code(), Some(0));
    let json4 = String::from_utf8(out4.stdout).unwrap();
    assert_eq!(
        json1, json4,
        "jobs=1 and jobs=4 must produce identical JSON"
    );

    assert!(json1.contains("\"schema\": \"ostensible-report/3\""));
    assert!(json1.contains("\"verdicts\": []"));
    assert!(json1.contains("\"kind\": \"tuple_assert\""));
    assert!(json1.contains("\"kind\": \"always_truthy_assert\""));
    assert!(json1.trim_start().starts_with('{') && json1.trim_end().ends_with('}'));

    let text_out = Command::new(bin())
        .args(["--static-only", "--python", "/nonexistent/python3"])
        .arg(&root)
        .output()
        .unwrap();
    assert_eq!(text_out.status.code(), Some(0));
    let text = String::from_utf8(text_out.stdout).unwrap();
    assert!(text.contains("mode - static only"), "{text}");
    assert!(text.contains("skipped in static-only mode"), "{text}");

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn port37_1_static_only_file_and_check_exit_codes() {
    let root = temp_dir("static-check");
    std::fs::write(
        root.join("test_clean.py"),
        "def test_ok(val):\n    assert val == 2\n",
    )
    .unwrap();
    std::fs::write(
        root.join("test_bad.py"),
        "def test_bad():\n    assert True\n",
    )
    .unwrap();

    let clean = Command::new(bin())
        .args([
            "--static-only",
            "--check",
            "--file",
            "test_clean.py",
            "--python",
            "/nonexistent/python3",
        ])
        .arg(&root)
        .output()
        .unwrap();
    assert_eq!(clean.status.code(), Some(0));

    let bad = Command::new(bin())
        .args([
            "--static-only",
            "--check",
            "--file",
            "test_bad.py",
            "--python",
            "/nonexistent/python3",
        ])
        .arg(&root)
        .output()
        .unwrap();
    assert_eq!(bad.status.code(), Some(1));

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn port37_1_static_only_deduplicates_skipped_conftest() {
    let root = temp_dir("static-conftest");
    std::fs::write(root.join("conftest.py"), [0xffu8, 0xfeu8, b'\n']).unwrap();
    std::fs::write(
        root.join("test_one.py"),
        "def test_1(x):\n    assert x == 1\n",
    )
    .unwrap();
    std::fs::write(
        root.join("test_two.py"),
        "def test_2(x):\n    assert x == 2\n",
    )
    .unwrap();

    let out = Command::new(bin())
        .args([
            "--static-only",
            "--jobs",
            "2",
            "--json",
            "--python",
            "/nonexistent/python3",
        ])
        .arg(&root)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    let json = String::from_utf8(out.stdout).unwrap();
    assert_eq!(
        json.matches("\"path\": \"conftest.py\"").count(),
        1,
        "broken conftest.py must be recorded once: {json}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn port37_2_format_selector_precedence_and_refusal() {
    let root = temp_dir("format-flag");
    std::fs::write(
        root.join("test_one.py"),
        "def test_1():\n    assert (1, 2)\n",
    )
    .unwrap();

    let json_alias = Command::new(bin())
        .args(["--static-only", "--json"])
        .arg(&root)
        .output()
        .unwrap();
    let format_json = Command::new(bin())
        .args(["--static-only", "--format", "json"])
        .arg(&root)
        .output()
        .unwrap();
    assert_eq!(json_alias.stdout, format_json.stdout);

    let sarif_wins = Command::new(bin())
        .args(["--static-only", "--json", "--format", "sarif"])
        .arg(&root)
        .output()
        .unwrap();
    assert_eq!(sarif_wins.status.code(), Some(0));
    let sarif = String::from_utf8(sarif_wins.stdout).unwrap();
    assert!(sarif.contains("\"version\": \"2.1.0\""));
    assert!(sarif.contains("\"$schema\": \"https://json.schemastore.org/sarif-2.1.0.json\""));
    assert!(sarif.contains("\"ruleId\": \"tuple_assert\""));
    assert!(sarif.contains("\"startLine\": 2"));

    let json_wins = Command::new(bin())
        .args(["--static-only", "--format", "sarif", "--json"])
        .arg(&root)
        .output()
        .unwrap();
    assert_eq!(json_wins.stdout, json_alias.stdout);

    let bad = Command::new(bin())
        .args(["--static-only", "--format", "bogus"])
        .arg(&root)
        .output()
        .unwrap();
    assert_eq!(bad.status.code(), Some(2));
    let stderr = String::from_utf8(bad.stderr).unwrap();
    assert!(stderr.contains("bogus"), "{stderr}");
    assert!(stderr.contains("invalid choice"), "{stderr}");

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn port37_2_sarif_includes_decorative_candidates_and_all_rules() {
    let mutant = Mutant {
        kind: "return_none".to_string(),
        line: 2,
        detail: "replace return with None".to_string(),
        source: "def f():\n    return None".to_string(),
    };
    let outcome = MutantOutcome {
        source_path: "app.py".to_string(),
        mutant,
        killed: false,
        timed_out: false,
    };
    let analysis = Analysis {
        project: "sample".to_string(),
        static_findings: vec![StaticFinding {
            kind: "always_truthy_assert".to_string(),
            path: "test_app.py".to_string(),
            line: 5,
            detail: "assertion on a non-empty constant or container literal is always true"
                .to_string(),
        }],
        verdicts: vec![
            FileVerdict {
                path: "test_app.py".to_string(),
                test_functions: vec!["test_deco".to_string()],
                baseline_ok: true,
                outcomes: vec![outcome.clone()],
                functions: vec![FunctionVerdict {
                    name: "test_deco".to_string(),
                    baseline_ok: true,
                    outcomes: vec![outcome.clone()],
                    baseline_timed_out: false,
                }],
                whole_file: false,
                no_tests: false,
                partial_selection: false,
                baseline_timed_out: false,
                inconclusive_reason: None,
            },
            FileVerdict {
                path: "test_whole.py".to_string(),
                test_functions: vec![],
                baseline_ok: true,
                outcomes: vec![outcome.clone()],
                functions: vec![],
                whole_file: true,
                no_tests: false,
                partial_selection: false,
                baseline_timed_out: false,
                inconclusive_reason: None,
            },
        ],
        collection_settings: vec![],
        settings_source: None,
        budget_seconds: None,
        budget_exhausted: false,
        scope_base: None,
        scope_base_sha: None,
        scope_files: vec![],
        skipped_files: vec![],
    };
    let sarif = to_sarif(&analysis);
    for rule_id in [
        "mock_return_value",
        "self_comparison",
        "constant_assert",
        "tuple_assert",
        "always_truthy_assert",
        "decorative_candidate",
    ] {
        assert!(
            sarif.contains(&format!("\"id\": \"{rule_id}\"")),
            "missing rule {rule_id}: {sarif}"
        );
    }
    assert!(sarif.contains("test_app.py::test_deco"), "{sarif}");
    assert!(sarif.contains("test_whole.py stayed green"), "{sarif}");

    let encoded_analysis = Analysis {
        static_findings: vec![StaticFinding {
            kind: "constant_assert".to_string(),
            path: "sub/test_a#b?.py".to_string(),
            line: 2,
            detail: "assertion on the constant true value".to_string(),
        }],
        verdicts: vec![],
        ..analysis
    };
    let encoded_sarif = to_sarif(&encoded_analysis);
    assert!(
        encoded_sarif.contains("\"uri\": \"sub/test_a%23b%3F.py\""),
        "{encoded_sarif}"
    );
}

#[test]
fn port37_1_static_only_honors_budget() {
    let root = temp_dir("static-budget");
    std::fs::write(root.join("test_a.py"), "def test_a():\n    assert True\n").unwrap();
    let out = Command::new(bin())
        .args([
            "--static-only",
            "--budget",
            "0.000000001",
            "--python",
            "/nonexistent/python3",
            "--json",
        ])
        .arg(&root)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    let json = String::from_utf8(out.stdout).unwrap();
    assert!(json.contains("\"budget_exhausted\": true"), "{json}");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn port37_2_completions_cover_static_only_and_format() {
    for shell in ["bash", "zsh", "fish", "powershell"] {
        let script = completions::script(shell).unwrap();
        assert!(
            script.contains("static-only"),
            "{shell} missing static-only"
        );
        assert!(script.contains("format"), "{shell} missing format");
        assert!(script.contains("sarif"), "{shell} missing sarif");
    }
}

#[test]
fn port37_3_tuple_assert_positive_and_negative_edges() {
    let pos = "def test_a(x, y):\n    assert (x == y, 'msg')\n    assert (x,)\n";
    let findings = scan_source(pos, "test_t.py", None, None).unwrap();
    assert_eq!(findings.len(), 2, "{findings:?}");
    assert!(findings.iter().all(|f| f.kind == "tuple_assert"));
    assert_eq!(
        findings[0].detail,
        "assertion on a non-empty tuple is always true"
    );

    let neg = "\
def helper(x, y):
    assert (x == y, 'not a test')

def test_edges(x, y, xs):
    assert x == y, 'valid msg'
    assert ()
    assert (*xs,)
";
    let findings = scan_source(neg, "test_t.py", None, None).unwrap();
    assert!(findings.is_empty(), "unexpected findings: {findings:?}");

    let mixed = "def test_m(xs):\n    assert (1, *xs)\n";
    let findings = scan_source(mixed, "test_t.py", None, None).unwrap();
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].kind, "tuple_assert");
}

#[test]
fn port37_3_always_truthy_assert_positive_and_negative_edges() {
    let pos = "\
def test_truthy(x):
    assert 'nonempty'
    assert b'bytes'
    assert 1
    assert 2.5
    assert 3j
    assert ...
    assert [x]
    assert {x}
    assert {'k': x}
";
    let findings = scan_source(pos, "test_a.py", None, None).unwrap();
    assert_eq!(findings.len(), 9, "{findings:?}");
    assert!(findings.iter().all(|f| f.kind == "always_truthy_assert"));

    let neg = "\
def test_falsy_and_other(xs, mapping):
    assert ''
    assert b''
    assert 0
    assert 0.0
    assert 0j
    assert []
    assert {}
    assert [*xs]
    assert {*xs}
    assert {**mapping}
    assert None
    assert False
    assert True
";
    let findings = scan_source(neg, "test_a.py", None, None).unwrap();
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].kind, "constant_assert");

    let mixed = "def test_m(xs, mapping):\n    assert [1, *xs]\n    assert {'a': 1, **mapping}\n";
    let findings = scan_source(mixed, "test_a.py", None, None).unwrap();
    assert_eq!(findings.len(), 2, "{findings:?}");
    assert!(findings.iter().all(|f| f.kind == "always_truthy_assert"));
}

#[test]
fn port37_4_parser_parity_yield_target_and_leading_zeros() {
    for src in [
        "def gen(a, b):\n    yield a, b\n    yield *a, b\n    yield a,\n",
        "def f(ctx, pair):\n    with ctx() as (a, b,):\n        pass\n    (c, d,) = pair\n    [e, g,] = pair\n",
        "x = 00\ny = 0_0\nz = 01.0\nw = 01e2\nc = 01j\nd = 00.5\n",
    ] {
        assert!(parse_module(src).is_ok(), "should parse:\n{src}");
    }
    for bad in ["def f():\n    g(yield a, b)\n", "x = 01\n", "y = 0_1\n"] {
        assert!(parse_module(bad).is_err(), "should refuse:\n{bad}");
    }
}
