//! ostensible asks whether a test can fail.
//!
//! Pure-Rust static tautology scanner (`mock_return_value`,
//! `self_comparison`, `constant_assert`, `tuple_assert`, and
//! `always_truthy_assert`) and batched
//! four-family `pytest` mutation panel (`return_none`,
//! `compare_invert`, `bool_negate`, and `constant_shift`) for
//! Python repositories, emitting deterministic `ostensible-report/3`
//! text and JSON reports.

pub mod cli;
pub mod completions;
pub mod globmatch;
pub mod ini;
pub mod inspect;
pub mod jsonvalue;
pub mod model;
pub mod mutations;
pub mod pyast;
pub mod pydata;
pub mod pyparse;
pub mod pyscan;
pub mod pyselect;
pub mod pytoken;
pub mod pyunparse;
pub mod pyvalue;
pub mod pywalk;
pub mod report;
pub mod runner;
pub mod settings;
pub mod toml;

pub use inspect::{inspect_source_str, SourceInspection};
pub use model::{
    aggregate_outcomes, Analysis, FileVerdict, FunctionVerdict, Mutant, MutantOutcome,
    StaticFinding,
};
pub use mutations::{generate_mutants, GenerateRefusal};
pub use report::{to_json, to_sarif, to_text, to_text_static_only};
pub use runner::{
    analyse_project, analyse_project_with_jobs, analyse_project_with_options,
    cleanup_active_resources, install_signal_handlers, interrupted_signal,
    sweep_stale_scratch_dirs, AnalysisOptions, RunnerError,
};
pub use settings::{
    file_matches, load_collection_settings, load_collection_settings_with_source, name_matches,
    parse_settings_str, CollectionSettings,
};
