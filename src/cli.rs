//! The command line door, stated by PORT11. The door reads one
//! positional project and the flags --json, --timeout,
//! --python, --check, --version and --jobs, on the
//! acceptance the port's probes recorded for the Python parser
//! it replaces, a flag abbreviated to a unique prefix, the
//! equals form for a valued flag, flags standing in any order
//! against the positional, a repeated valued flag keeping its
//! last value, a negative number reading as a value, and the
//! separator -- making every token after it positional. The
//! usage and help and error texts are the door's own, the
//! Python parser's texts standing outside parity under the
//! divergence PORT11-2 states. PORT26 adds the python flag,
//! the interpreter resolution across the flag, the project
//! virtualenv, VIRTUAL_ENV and python3, and the pre-flight
//! probe that refuses where the chosen interpreter cannot
//! import pytest. PORT27 adds the version door and the check
//! flag, and the refusals naming their cause in place of the
//! one generic line. PORT29 adds the jobs flag, its value
//! reading as a positive integer alone and its refusals naming
//! their cause in the same form.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::report::{to_json, to_sarif, to_text, to_text_static_only};
use crate::runner::{
    analyse_project_with_options, cleanup_active_resources, install_signal_handlers,
    interrupted_signal, pytest_importable, AnalysisOptions,
};

/// The one line every usage refusal prints.
pub const USAGE: &str =
    "usage: ostensible [--json] [--format FORMAT] [--static-only] [--timeout SECONDS] [--budget SECONDS] [--python PATH] [--changed BASE] [--file PATH] [--pytest-arg ARG] [--check] [--version] [--jobs N] [--completions SHELL] <project>";

const HELP: &str = "usage: ostensible [--json] [--format FORMAT] [--static-only] [--timeout SECONDS] [--budget SECONDS] [--python PATH] [--changed BASE] [--file PATH] [--pytest-arg ARG] [--check] [--version] [--jobs N] [--completions SHELL] <project>

Name the tests that no mutation in a fixed panel can turn red.

options:
  -h, --help  show this help and exit
  --json  print the report as JSON instead of text
  --format FORMAT  choose output format text, json, or sarif (default text)
  --static-only  run only the pure-Rust static tautology scan with no pytest execution
  --timeout SECONDS  the timeout in seconds for each single test file run, standing at 30 where no flag gives it
  --budget SECONDS  total wall-clock budget in seconds across the run before marking unjudged files inconclusive
  --python PATH  the interpreter that runs the tests, standing resolved from the project and the environment where no flag gives it
  --changed BASE  judge only test files added or modified against git ref BASE and mutate only their imported sources
  --file PATH  judge only the named test file and its imported sources (repeatable)
  --pytest-arg ARG  forward an extra argument to each pytest invocation (repeatable)
  --check  exit at one where the report carries a static finding or a decorative candidate and at zero where it carries neither
  -V, --version  print the version and exit
  --jobs N  run the independent runs of the analysis across N worker threads, standing at one where no flag gives it
  --completions SHELL  print a shell completion script for bash, zsh, fish, or powershell and exit
";

const LONG_FLAGS: [&str; 14] = [
    "--help",
    "--json",
    "--format",
    "--static-only",
    "--timeout",
    "--budget",
    "--python",
    "--changed",
    "--file",
    "--pytest-arg",
    "--check",
    "--version",
    "--jobs",
    "--completions",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OutputFormat {
    Text,
    Json,
    Sarif,
}

enum Parsed {
    Help,
    Version,
    Completions(&'static str),
    Run {
        project: PathBuf,
        project_text: String,
        format: OutputFormat,
        static_only: bool,
        timeout: f64,
        budget: Option<f64>,
        python: Option<String>,
        changed: Option<String>,
        files: Vec<PathBuf>,
        pytest_args: Vec<String>,
        check: bool,
        jobs: usize,
    },
    Refuse(String),
}

/// Record the first refusal cause the reading meets, in token
/// order, as PORT27-3 states. A cause already standing stands.
fn note_cause(cause: &mut Option<String>, text: String) {
    if cause.is_none() {
        *cause = Some(text);
    }
}

/// The refusal the parse returns at an immediate refusal point,
/// naming the cause already standing where one stands and the
/// point's own cause where none does.
fn refusal(cause: &Option<String>, own: String) -> Parsed {
    Parsed::Refuse(cause.clone().unwrap_or(own))
}

/// A token reads as a negative number, and so as a value or a
/// positional and never as an option, when it opens with a dash
/// and a digit, or a dash and a point and a digit.
fn is_negative_number(token: &str) -> bool {
    let rest = match token.strip_prefix('-') {
        Some(rest) => rest,
        None => return false,
    };
    rest.chars().next().is_some_and(|c| c.is_ascii_digit())
        || rest
            .strip_prefix('.')
            .is_some_and(|r| r.chars().next().is_some_and(|c| c.is_ascii_digit()))
}

fn is_option_like(token: &str) -> bool {
    token.len() > 1 && token.starts_with('-') && !is_negative_number(token)
}

/// Read a timeout value the way a Python float reads, the
/// spellings the two readers share. An underscore stands only
/// between two digits, as the Python reader requires, and the
/// value may carry whitespace at its ends.
fn read_timeout(text: &str) -> Option<f64> {
    let trimmed = text.trim_matches(|c: char| c.is_ascii_whitespace());
    if trimmed.is_empty() {
        return None;
    }
    let bytes = trimmed.as_bytes();
    let mut cleaned = String::with_capacity(trimmed.len());
    for (index, ch) in trimmed.chars().enumerate() {
        if ch == '_' {
            let before = index > 0 && bytes[index - 1].is_ascii_digit();
            let after = index + 1 < bytes.len() && bytes[index + 1].is_ascii_digit();
            if !before || !after {
                return None;
            }
        } else {
            cleaned.push(ch);
        }
    }
    cleaned.parse::<f64>().ok()
}

/// Read a jobs value as a positive integer alone, in decimal
/// digits. Any other spelling, and the zero value, reads as
/// no value.
fn read_jobs(text: &str) -> Option<usize> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    match text.parse::<usize>() {
        Ok(value) if value > 0 => Some(value),
        _ => None,
    }
}

fn read_budget(text: &str) -> Option<f64> {
    let value = read_timeout(text)?;
    if value.is_finite() && value > 0.0 {
        Some(value)
    } else {
        None
    }
}

fn parse(args: &[OsString]) -> Parsed {
    let mut project: Option<(PathBuf, String)> = None;
    let mut format = OutputFormat::Text;
    let mut static_only = false;
    let mut timeout: f64 = 30.0;
    let mut budget: Option<f64> = None;
    let mut python: Option<String> = None;
    let mut changed: Option<String> = None;
    let mut files: Vec<PathBuf> = Vec::new();
    let mut pytest_args: Vec<String> = Vec::new();
    let mut check = false;
    let mut jobs: usize = 1;
    let mut deferred_cause: Option<String> = None;
    let mut separated = false;
    let mut index = 0;
    while index < args.len() {
        let arg = &args[index];
        index += 1;
        if separated {
            if project.is_none() {
                project = Some((PathBuf::from(arg), arg.to_string_lossy().into_owned()));
            } else {
                note_cause(
                    &mut deferred_cause,
                    format!("unrecognized argument {}", arg.to_string_lossy()),
                );
            }
            continue;
        }
        let token = arg.to_str();
        let text = match token {
            Some(text) => text,
            None => {
                // A token that is not text is never a flag. It can
                // only stand as the positional, in its own bytes.
                if project.is_none() {
                    project = Some((PathBuf::from(arg), arg.to_string_lossy().into_owned()));
                } else {
                    note_cause(
                        &mut deferred_cause,
                        format!("unrecognized argument {}", arg.to_string_lossy()),
                    );
                }
                continue;
            }
        };
        if text == "--" {
            separated = true;
            continue;
        }
        if !is_option_like(text) {
            if project.is_none() {
                project = Some((PathBuf::from(arg), text.to_string()));
            } else {
                note_cause(&mut deferred_cause, format!("unrecognized argument {text}"));
            }
            continue;
        }
        if let Some(long) = text.strip_prefix("--") {
            let (name, inline) = match long.split_once('=') {
                Some((name, value)) => (format!("--{name}"), Some(value.to_string())),
                None => (text.to_string(), None),
            };
            let matched: Vec<&str> = LONG_FLAGS
                .iter()
                .filter(|flag| flag == &&name || flag.starts_with(&name))
                .copied()
                .collect();
            if matched.len() != 1 {
                note_cause(&mut deferred_cause, format!("unrecognized argument {text}"));
                continue;
            }
            match matched[0] {
                "--help" => {
                    if let Some(value) = inline {
                        return refusal(
                            &deferred_cause,
                            format!("argument --help: ignored explicit argument {value}"),
                        );
                    }
                    return Parsed::Help;
                }
                "--version" => {
                    if let Some(value) = inline {
                        return refusal(
                            &deferred_cause,
                            format!("argument --version: ignored explicit argument {value}"),
                        );
                    }
                    return Parsed::Version;
                }
                "--json" => {
                    if let Some(value) = inline {
                        return refusal(
                            &deferred_cause,
                            format!("argument --json: ignored explicit argument {value}"),
                        );
                    }
                    format = OutputFormat::Json;
                }
                "--static-only" => {
                    if let Some(value) = inline {
                        return refusal(
                            &deferred_cause,
                            format!("argument --static-only: ignored explicit argument {value}"),
                        );
                    }
                    static_only = true;
                }
                "--check" => {
                    if let Some(value) = inline {
                        return refusal(
                            &deferred_cause,
                            format!("argument --check: ignored explicit argument {value}"),
                        );
                    }
                    check = true;
                }
                _ => {
                    let allow_option_value = matched[0] == "--pytest-arg";
                    let value = match inline {
                        Some(value) => value,
                        None => {
                            if index >= args.len() {
                                return refusal(
                                    &deferred_cause,
                                    format!("argument {}: expected one argument", matched[0]),
                                );
                            }
                            let next = &args[index];
                            match next.to_str() {
                                Some(next_text)
                                    if allow_option_value || !is_option_like(next_text) =>
                                {
                                    index += 1;
                                    next_text.to_string()
                                }
                                _ => {
                                    return refusal(
                                        &deferred_cause,
                                        format!("argument {}: expected one argument", matched[0]),
                                    );
                                }
                            }
                        }
                    };
                    if matched[0] == "--timeout" {
                        match read_timeout(&value) {
                            Some(parsed) => timeout = parsed,
                            None => {
                                return refusal(
                                    &deferred_cause,
                                    format!("argument --timeout: invalid float value {value}"),
                                );
                            }
                        }
                    } else if matched[0] == "--budget" {
                        match read_budget(&value) {
                            Some(parsed) => budget = Some(parsed),
                            None => {
                                return refusal(
                                    &deferred_cause,
                                    format!("argument --budget: invalid float value {value}"),
                                );
                            }
                        }
                    } else if matched[0] == "--jobs" {
                        match read_jobs(&value) {
                            Some(parsed) => jobs = parsed,
                            None => {
                                return refusal(
                                    &deferred_cause,
                                    format!("argument --jobs: invalid integer value {value}"),
                                );
                            }
                        }
                    } else if matched[0] == "--completions" {
                        let shell = match value.as_str() {
                            "bash" => "bash",
                            "zsh" => "zsh",
                            "fish" => "fish",
                            "powershell" => "powershell",
                            _ => {
                                return refusal(
                                    &deferred_cause,
                                    format!(
                                        "argument --completions: invalid choice {value} (choose from bash, zsh, fish, powershell)"
                                    ),
                                );
                            }
                        };
                        return Parsed::Completions(shell);
                    } else if matched[0] == "--format" {
                        format = match value.as_str() {
                            "text" => OutputFormat::Text,
                            "json" => OutputFormat::Json,
                            "sarif" => OutputFormat::Sarif,
                            _ => {
                                return refusal(
                                    &deferred_cause,
                                    format!(
                                        "argument --format: invalid choice {value} (choose from text, json, sarif)"
                                    ),
                                );
                            }
                        };
                    } else if matched[0] == "--changed" {
                        if value.trim().is_empty() {
                            return refusal(
                                &deferred_cause,
                                "argument --changed: expected non-empty base ref".to_string(),
                            );
                        }
                        changed = Some(value);
                    } else if matched[0] == "--file" {
                        if value.trim().is_empty() {
                            return refusal(
                                &deferred_cause,
                                "argument --file: expected non-empty path".to_string(),
                            );
                        }
                        files.push(PathBuf::from(value));
                    } else if matched[0] == "--pytest-arg" {
                        pytest_args.push(value);
                    } else {
                        python = Some(value);
                    }
                }
            }
            continue;
        }
        // A single dash token. The help flag fires on its first
        // letter, as the parser it replaces fires it, and the
        // version door fires on its first letter the same way.
        if text[1..].starts_with('h') {
            return Parsed::Help;
        }
        if text[1..].starts_with('V') {
            return Parsed::Version;
        }
        note_cause(&mut deferred_cause, format!("unrecognized argument {text}"));
    }
    if let Some(cause) = deferred_cause {
        return Parsed::Refuse(cause);
    }
    match project {
        Some((project, project_text)) => Parsed::Run {
            project,
            project_text,
            format,
            static_only,
            timeout,
            budget,
            python,
            changed,
            files,
            pytest_args,
            check,
            jobs,
        },
        None => Parsed::Refuse("the project argument is required".to_string()),
    }
}

/// Run the door over the process arguments after the program
/// name and return the exit code the process stands at.
pub fn run(args: &[OsString]) -> i32 {
    match parse(args) {
        Parsed::Help => {
            print!("{HELP}");
            0
        }
        Parsed::Version => {
            println!("ostensible {}", env!("CARGO_PKG_VERSION"));
            0
        }
        Parsed::Completions(shell) => {
            if let Some(script) = crate::completions::script(shell) {
                print!("{script}");
            }
            0
        }
        Parsed::Refuse(cause) => {
            eprintln!("{USAGE}");
            eprintln!("ostensible: error: {cause}");
            2
        }
        Parsed::Run {
            project,
            project_text,
            format,
            static_only,
            timeout,
            budget,
            python,
            changed,
            files,
            pytest_args,
            check,
            jobs,
        } => {
            if !project.is_dir() {
                eprintln!("project directory not found - {project_text}");
                return 2;
            }
            let interpreter = resolve_interpreter(&project, python.as_deref());
            if !static_only && !pytest_importable(&interpreter) {
                eprintln!(
                    "pytest is not available to the chosen interpreter - {}",
                    interpreter.display()
                );
                return 2;
            }
            install_signal_handlers();
            let options = AnalysisOptions {
                jobs,
                budget_seconds: budget,
                changed_base: changed,
                test_files: files,
                pytest_args,
                static_only,
            };
            match analyse_project_with_options(&project, timeout, &interpreter, &options) {
                Ok(analysis) => {
                    if let Some(sig) = interrupted_signal() {
                        cleanup_active_resources();
                        return 128 + sig;
                    }
                    match format {
                        OutputFormat::Text => {
                            if static_only {
                                print!("{}", to_text_static_only(&analysis));
                            } else {
                                print!("{}", to_text(&analysis));
                            }
                        }
                        OutputFormat::Json => println!("{}", to_json(&analysis)),
                        OutputFormat::Sarif => println!("{}", to_sarif(&analysis)),
                    }
                    if check
                        && (!analysis.static_findings.is_empty()
                            || analysis
                                .verdicts
                                .iter()
                                .any(|verdict| verdict.status() == "decorative_candidate"))
                    {
                        1
                    } else {
                        0
                    }
                }
                Err(error) => {
                    if let Some(sig) = interrupted_signal() {
                        cleanup_active_resources();
                        return 128 + sig;
                    }
                    eprintln!("{}", error.message);
                    2
                }
            }
        }
    }
}

/// The interpreter standing under a virtualenv root, at
/// bin/python3, or at Scripts/python.exe on Windows.
fn venv_interpreter(base: &Path) -> PathBuf {
    if cfg!(windows) {
        base.join("Scripts").join("python.exe")
    } else {
        base.join("bin").join("python3")
    }
}

/// Resolve the interpreter of a run, stated by PORT26-2. An
/// interpreter named by the flag stands as named. Where no flag
/// names one, the project's own virtualenv stands first, then
/// the interpreter of VIRTUAL_ENV where the variable is set and
/// not empty, a preference whose interpreter file does not
/// stand falling through to the next, and python3 stands last.
fn resolve_interpreter(project: &Path, named: Option<&str>) -> PathBuf {
    if let Some(named) = named {
        return PathBuf::from(named);
    }
    let project_venv = venv_interpreter(&project.join(".venv"));
    if project_venv.is_file() {
        return project_venv;
    }
    if let Ok(virtual_env) = std::env::var("VIRTUAL_ENV") {
        if !virtual_env.is_empty() {
            let env_interpreter = venv_interpreter(Path::new(&virtual_env));
            if env_interpreter.is_file() {
                return env_interpreter;
            }
        }
    }
    PathBuf::from("python3")
}
