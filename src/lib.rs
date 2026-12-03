//! ostensible asks whether a test can fail.
//!
//! This crate is the Rust port of the Python package of the same
//! name, built slice by slice against the landed Python, which
//! stands as the behavioural specification. The crate carries
//! the report reading whole, the collection settings reading
//! whole, the static scan whole with the Python source parser
//! it carries, and the mutant generation whole. The execution
//! machinery stands ported under PORT10 and the command line
//! under PORT11, and no Python stands in the implementation
//! from PORT11 on.

pub mod cli;
pub mod globmatch;
pub mod ini;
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

pub use model::{
    aggregate_outcomes, Analysis, FileVerdict, FunctionVerdict, Mutant, MutantOutcome,
    StaticFinding,
};
pub use mutations::{generate_mutants, GenerateRefusal};
pub use runner::{analyse_project, analyse_project_with_jobs, RunnerError};
pub use settings::{
    file_matches, load_collection_settings, load_collection_settings_with_source, name_matches,
    CollectionSettings,
};
