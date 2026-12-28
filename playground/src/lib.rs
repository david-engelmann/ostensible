use ostensible::jsonvalue::{dumps_sorted_indented, JsonValue};
use ostensible::{inspect_source_str, parse_settings_str};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn info_json() -> String {
    dumps_sorted_indented(&JsonValue::Object(vec![
        ("name".to_string(), JsonValue::Str("ostensible".to_string())),
        (
            "version".to_string(),
            JsonValue::Str(env!("CARGO_PKG_VERSION").to_string()),
        ),
        (
            "schema".to_string(),
            JsonValue::Str("ostensible-report/3".to_string()),
        ),
        (
            "operators".to_string(),
            JsonValue::List(vec![
                JsonValue::Str("return_none".to_string()),
                JsonValue::Str("compare_invert".to_string()),
                JsonValue::Str("bool_negate".to_string()),
                JsonValue::Str("constant_shift".to_string()),
            ]),
        ),
        (
            "static_patterns".to_string(),
            JsonValue::List(vec![
                JsonValue::Str("mock_return_value".to_string()),
                JsonValue::Str("self_comparison".to_string()),
                JsonValue::Str("constant_assert".to_string()),
                JsonValue::Str("tuple_assert".to_string()),
                JsonValue::Str("always_truthy_assert".to_string()),
            ]),
        ),
    ]))
}

#[wasm_bindgen]
pub fn inspect_json(
    test_src: &str,
    code_src: &str,
    conftest_src: &str,
    settings_name: &str,
    settings_src: &str,
) -> String {
    let settings = if settings_src.trim().is_empty() {
        None
    } else {
        let fname = if settings_name.trim().is_empty() {
            "pytest.toml"
        } else {
            settings_name.trim()
        };
        Some(parse_settings_str(fname, settings_src))
    };
    let supply = if conftest_src.trim().is_empty() {
        Vec::new()
    } else {
        vec![conftest_src.to_string()]
    };
    inspect_source_str(
        test_src,
        "test_module.py",
        code_src,
        &supply,
        settings.as_ref(),
    )
    .to_json()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn info_reports_four_operators_and_five_patterns() {
        let json = info_json();
        assert!(json.contains("\"ostensible-report/3\""));
        assert!(json.contains("\"return_none\""));
        assert!(json.contains("\"mock_return_value\""));
        assert!(json.contains("\"tuple_assert\""));
        assert!(json.contains("\"always_truthy_assert\""));
    }

    #[test]
    fn inspect_demo_project_finds_mock_tautology_and_mutants() {
        let test_greeter = include_str!("../../examples/demo_project/test_greeter.py");
        let greeter = include_str!("../../examples/demo_project/greeter.py");
        let json = inspect_json(test_greeter, greeter, "", "", "");
        assert!(json.contains("\"kind\": \"mock_return_value\""), "{json}");
        assert!(json.contains("\"kind\": \"return_none\""), "{json}");
        assert!(json.contains("\"test_fetch_returns_what_it_was_told\""), "{json}");
    }

    #[test]
    fn inspect_conftest_and_custom_settings_together() {
        let test_src = "def check_item(api_client):\n    assert api_client.ping() == 99\n";
        let conftest = "import pytest\nfrom unittest.mock import Mock\n\n@pytest.fixture\ndef api_client():\n    c = Mock()\n    c.ping.return_value = 99\n    yield c\n";
        let settings = "[pytest]\npython_functions = [\"check_*\"]\n";
        let json = inspect_json(test_src, "def ping():\n    return 99\n", conftest, "pytest.toml", settings);
        assert!(json.contains("\"check_item\""), "{json}");
        assert!(json.contains("\"kind\": \"mock_return_value\""), "{json}");
    }
}
