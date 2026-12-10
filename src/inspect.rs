//! Pure-memory source inspection for WebAssembly and library callers.
//!
//! Combines the pure-Rust static tautology scan, selectable item discovery,
//! and four-operator AST mutator without touching the filesystem or spawning Python.

use crate::jsonvalue::{dumps_sorted_indented, JsonValue};
use crate::model::{Mutant, StaticFinding};
use crate::mutations::generate_mutants;
use crate::pyscan::scan_source;
use crate::pyselect::selectable_test_items;
use crate::settings::CollectionSettings;

/// Result of inspecting in-memory test, source, and `conftest.py` texts.
#[derive(Debug, Clone, PartialEq)]
pub struct SourceInspection {
    pub test_items: Vec<String>,
    pub static_findings: Vec<StaticFinding>,
    pub mutants: Vec<Mutant>,
    pub test_error: Option<String>,
    pub source_error: Option<String>,
    pub collection_settings: Vec<(String, Vec<String>)>,
}

impl SourceInspection {
    /// Convert this inspection into a deterministic [`JsonValue`] object.
    pub fn to_dict(&self) -> JsonValue {
        let mut pairs = vec![
            (
                "schema".to_string(),
                JsonValue::Str("ostensible-inspect/1".to_string()),
            ),
            (
                "test_items".to_string(),
                JsonValue::List(
                    self.test_items
                        .iter()
                        .map(|name| JsonValue::Str(name.clone()))
                        .collect(),
                ),
            ),
            (
                "static_findings".to_string(),
                JsonValue::List(self.static_findings.iter().map(|f| f.to_dict()).collect()),
            ),
            (
                "mutants".to_string(),
                JsonValue::List(
                    self.mutants
                        .iter()
                        .map(|m| {
                            JsonValue::Object(vec![
                                ("kind".to_string(), JsonValue::Str(m.kind.clone())),
                                ("line".to_string(), JsonValue::Int(m.line)),
                                ("detail".to_string(), JsonValue::Str(m.detail.clone())),
                                ("source".to_string(), JsonValue::Str(m.source.clone())),
                            ])
                        })
                        .collect(),
                ),
            ),
        ];
        if let Some(err) = &self.test_error {
            pairs.push(("test_error".to_string(), JsonValue::Str(err.clone())));
        }
        if let Some(err) = &self.source_error {
            pairs.push(("source_error".to_string(), JsonValue::Str(err.clone())));
        }
        if !self.collection_settings.is_empty() {
            pairs.push((
                "collection_settings".to_string(),
                JsonValue::Object(
                    self.collection_settings
                        .iter()
                        .map(|(k, vals)| {
                            (
                                k.clone(),
                                JsonValue::List(
                                    vals.iter().map(|v| JsonValue::Str(v.clone())).collect(),
                                ),
                            )
                        })
                        .collect(),
                ),
            ));
        }
        JsonValue::Object(pairs)
    }

    /// Render this inspection as sorted-key indented JSON.
    pub fn to_json(&self) -> String {
        dumps_sorted_indented(&self.to_dict())
    }
}

/// Inspect in-memory Python test, code-under-test, and `conftest.py` supply sources
/// using pure-Rust parsing, static tautology scanning, item selection, and mutation generation.
pub fn inspect_source_str(
    test_source: &str,
    test_path: &str,
    code_source: &str,
    supply_sources: &[String],
    settings: Option<&CollectionSettings>,
) -> SourceInspection {
    let supply_opt = if supply_sources.is_empty() {
        None
    } else {
        Some(supply_sources)
    };
    let mut test_error = None;
    let test_items = match selectable_test_items(test_source, settings) {
        Ok(items) => items,
        Err(refusal) => {
            test_error = Some(refusal.message);
            Vec::new()
        }
    };
    let static_findings = match scan_source(test_source, test_path, settings, supply_opt) {
        Ok(findings) => findings,
        Err(refusal) => {
            if test_error.is_none() {
                test_error = Some(refusal.message);
            }
            Vec::new()
        }
    };
    let mut source_error = None;
    let mutants = if code_source.trim().is_empty() {
        Vec::new()
    } else {
        match generate_mutants(code_source) {
            Ok(items) => items,
            Err(refusal) => {
                source_error = Some(refusal.message);
                Vec::new()
            }
        }
    };
    let collection_settings = settings
        .map(CollectionSettings::non_defaults)
        .unwrap_or_default();

    SourceInspection {
        test_items,
        static_findings,
        mutants,
        test_error,
        source_error,
        collection_settings,
    }
}
