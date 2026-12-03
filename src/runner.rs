//! The execution machinery of the Python runner, ported whole
//! under PORT10. Discovery, the conftest chain fold, the pairing
//! of sources, the scratch copies, the runs of pytest over those
//! copies with their timeout discipline, and the assembly of the
//! analysis from the runs, filling the model of PORT-2 exactly as
//! the Python machinery fills its own. PORT26 states the
//! excluded trees in discovery and in the scratch copy, the
//! preserved symlinks of the copy, and the pre-flight probe the
//! door runs over the chosen interpreter. PORT29 states the
//! batched runs, one pytest run over a whole test file for its
//! baseline and one for each of its mutants with the per item
//! outcomes read from the run's JUnit report, the worker threads
//! the independent runs stand across, and the progress lines the
//! runner prints to the error stream where it is a terminal.

use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::model::{
    aggregate_outcomes, Analysis, FileVerdict, FunctionVerdict, Mutant, MutantOutcome,
};
use crate::mutations::generate_mutants;
use crate::pyscan::scan_file;
use crate::pyselect::{has_unselected_test_shapes, selectable_test_items};
use crate::settings::{
    file_matches, folder_source, load_collection_settings_with_source, CollectionSettings,
};

/// A refusal of the machinery. Where the Python raises, the port
/// refuses in its own wording, the standing port discipline.
#[derive(Debug, Clone, PartialEq)]
pub struct RunnerError {
    pub message: String,
}

impl RunnerError {
    fn new(message: &str) -> Self {
        RunnerError {
            message: message.to_string(),
        }
    }
}

type Result<T> = std::result::Result<T, RunnerError>;

/// The directory names the discovery walk and the scratch
/// copy pass over whole, stated by PORT26-4 and PORT26-5,
/// beside the copy's standing skips.
const EXCLUDED_TREES: [&str; 11] = [
    ".venv",
    "venv",
    "env",
    ".tox",
    ".nox",
    ".mypy_cache",
    ".ruff_cache",
    "node_modules",
    "build",
    "dist",
    "site-packages",
];

fn is_excluded_tree(name: &str) -> bool {
    EXCLUDED_TREES.contains(&name)
}

fn read_text(path: &Path) -> Result<String> {
    let bytes = std::fs::read(path).map_err(|_| RunnerError::new("the file could not be read"))?;
    String::from_utf8(bytes).map_err(|_| RunnerError::new("the file does not decode as UTF-8"))
}

fn relative_posix(path: &Path, base: &Path) -> String {
    let relative = path.strip_prefix(base).unwrap_or(path);
    relative
        .components()
        .map(|part| part.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<String>>()
        .join("/")
}

fn is_test_file(path: &Path, settings: &CollectionSettings, project: &Path) -> bool {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    if let Some(patterns) = &settings.python_files {
        let relative = relative_posix(path, project);
        return file_matches(&relative, &name, patterns);
    }
    name.starts_with("test_") || name.ends_with("_test.py")
}

fn discover(project: &Path, settings: &CollectionSettings) -> Result<(Vec<PathBuf>, Vec<PathBuf>)> {
    let mut all: Vec<PathBuf> = Vec::new();
    let mut pending = vec![project.to_path_buf()];
    while let Some(folder) = pending.pop() {
        let entries = std::fs::read_dir(&folder)
            .map_err(|_| RunnerError::new("the project could not be walked"))?;
        for entry in entries {
            let entry = entry.map_err(|_| RunnerError::new("the project could not be walked"))?;
            let path = entry.path();
            let kind = entry
                .file_type()
                .map_err(|_| RunnerError::new("the project could not be walked"))?;
            if kind.is_dir() {
                let name = path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default();
                if !is_excluded_tree(&name) {
                    pending.push(path);
                }
            } else if kind.is_file() && path.extension().map(|ext| ext == "py").unwrap_or(false) {
                all.push(path);
            }
        }
    }
    all.sort();
    let mut tests: Vec<PathBuf> = Vec::new();
    let mut sources: Vec<PathBuf> = Vec::new();
    for path in all {
        let dotted = path
            .strip_prefix(project)
            .unwrap_or(&path)
            .components()
            .any(|part| part.as_os_str().to_string_lossy().starts_with('.'));
        if dotted {
            continue;
        }
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        if is_test_file(&path, settings, project) || name == "conftest.py" {
            tests.push(path);
        } else {
            sources.push(path);
        }
    }
    let test_files: Vec<PathBuf> = tests
        .into_iter()
        .filter(|path| is_test_file(path, settings, project))
        .collect();
    Ok((test_files, sources))
}

fn chain_floor(project: &Path, test_file: &Path) -> PathBuf {
    let mut folder = test_file
        .parent()
        .map(|parent| parent.to_path_buf())
        .unwrap_or_else(|| project.to_path_buf());
    loop {
        if folder_source(&folder).is_some() || folder.join("pyproject.toml").is_file() {
            return folder;
        }
        if folder == project {
            return project.to_path_buf();
        }
        match folder.parent() {
            Some(parent) => folder = parent.to_path_buf(),
            None => return project.to_path_buf(),
        }
    }
}

fn conftest_chain(project: &Path, test_file: &Path) -> Result<Vec<String>> {
    let floor = chain_floor(project, test_file);
    let mut folders: Vec<PathBuf> = Vec::new();
    let mut folder = test_file
        .parent()
        .map(|parent| parent.to_path_buf())
        .unwrap_or_else(|| project.to_path_buf());
    while folder != floor {
        folders.push(folder.clone());
        match folder.parent() {
            Some(parent) => folder = parent.to_path_buf(),
            None => break,
        }
    }
    folders.push(floor);
    let mut sources: Vec<String> = Vec::new();
    for folder in folders.iter().rev() {
        let candidate = folder.join("conftest.py");
        if candidate.is_file() {
            if let Ok(source) = read_text(&candidate) {
                if crate::pyscan::scan_source(
                    "",
                    "conftest.py",
                    None,
                    Some(std::slice::from_ref(&source)),
                )
                .is_ok()
                {
                    sources.push(source);
                }
            }
        }
    }
    Ok(sources)
}

fn paired_sources(test_file: &Path, sources: &[PathBuf]) -> Vec<PathBuf> {
    let stem = test_file
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let wanted = if let Some(rest) = stem.strip_prefix("test_") {
        rest.to_string()
    } else if let Some(rest) = stem.strip_suffix("_test.py") {
        format!("{rest}.py")
    } else {
        stem.clone()
    };
    let matched: Vec<PathBuf> = sources
        .iter()
        .filter(|path| {
            path.file_name()
                .map(|name| name.to_string_lossy() == wanted)
                .unwrap_or(false)
        })
        .cloned()
        .collect();
    if matched.is_empty() {
        sources.to_vec()
    } else {
        matched
    }
}

static COPY_COUNTER: AtomicU64 = AtomicU64::new(0);

fn copy_project(project: &Path, governing_file: Option<&Path>) -> Result<(PathBuf, PathBuf)> {
    let serial = COPY_COUNTER.fetch_add(1, Ordering::SeqCst);
    let scratch = std::env::temp_dir().join(format!("ostensible-{}-{serial}", std::process::id()));
    let target = scratch.join("project");
    let outcome = (|| -> Result<()> {
        copy_tree(project, &target, project, &target)?;
        if let Some(governing) = governing_file {
            let name = governing
                .file_name()
                .map(|name| name.to_os_string())
                .unwrap_or_default();
            std::fs::copy(governing, scratch.join(name))
                .map_err(|_| RunnerError::new("the governing source could not be copied"))?;
        }
        Ok(())
    })();
    match outcome {
        Ok(()) => Ok((scratch, target)),
        Err(error) => {
            let _ = std::fs::remove_dir_all(&scratch);
            Err(error)
        }
    }
}

fn copy_tree(root_from: &Path, root_to: &Path, from: &Path, to: &Path) -> Result<()> {
    std::fs::create_dir_all(to)
        .map_err(|_| RunnerError::new("the scratch copy could not be made"))?;
    let entries = std::fs::read_dir(from)
        .map_err(|_| RunnerError::new("the scratch copy could not be made"))?;
    for entry in entries {
        let entry = entry.map_err(|_| RunnerError::new("the scratch copy could not be made"))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == "__pycache__" || name == ".git" || name == ".pytest_cache" {
            continue;
        }
        let kind = entry
            .file_type()
            .map_err(|_| RunnerError::new("the scratch copy could not be made"))?;
        let destination = to.join(entry.file_name());
        if kind.is_dir() {
            if is_excluded_tree(&name) {
                continue;
            }
            copy_tree(root_from, root_to, &entry.path(), &destination)?;
        } else if kind.is_file() {
            if name.ends_with(".pyc") {
                continue;
            }
            if name.ends_with(".py") && std::fs::File::open(entry.path()).is_err() {
                continue;
            }
            std::fs::copy(entry.path(), &destination)
                .map_err(|_| RunnerError::new("the scratch copy could not be made"))?;
        } else if kind.is_symlink() {
            copy_link(root_from, root_to, &entry.path(), &destination)?;
        }
    }
    Ok(())
}

/// Settle a path lexically, folding away the single dot
/// components and settling the double dot components against
/// the components before them, with no reading of the
/// filesystem.
fn settle_lexical(path: &Path) -> PathBuf {
    let mut settled = PathBuf::new();
    for part in path.components() {
        match part {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                settled.pop();
            }
            other => settled.push(other.as_os_str()),
        }
    }
    settled
}

/// Carry a symlink into the scratch under the isolation the
/// first build amendment to PORT26-5 states. The link's
/// target is resolved against the tree being copied. A
/// target inside the tree is carried as a link, a relative
/// spelling as spelled and an absolute spelling rewritten
/// to the twin inside the scratch. A target outside the
/// tree is carried as a regular copy of its content where
/// it stands as a file, and passed over where it stands as
/// a directory or does not stand, so nothing inside the
/// scratch names a path outside the scratch. Off Unix a
/// symlink stands uncopied, as it stood before the slice.
#[cfg(unix)]
fn resolve_deepest_ancestor(path: &Path) -> Option<PathBuf> {
    use std::path::Component;
    let mut cursor = path;
    let mut tail: Vec<std::ffi::OsString> = Vec::new();
    loop {
        if let Ok(canon) = std::fs::canonicalize(cursor) {
            let mut rebuilt = canon;
            for part in tail.into_iter().rev() {
                rebuilt.push(part);
            }
            return Some(rebuilt);
        }
        let mut comps = cursor.components();
        match comps.next_back()? {
            Component::Normal(name) => {
                tail.push(name.to_os_string());
                cursor = comps.as_path();
            }
            Component::CurDir => {
                cursor = comps.as_path();
            }
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return None;
            }
        }
    }
}

#[cfg(unix)]
fn stays_within_root_lexically(root_from: &Path, base: &Path, spelled: &Path) -> bool {
    use std::path::Component;
    let Ok(mut rel_cursor) = base.strip_prefix(root_from).map(Path::to_path_buf) else {
        return false;
    };
    for part in spelled.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                if !rel_cursor.pop() {
                    return false;
                }
            }
            Component::Normal(name) => rel_cursor.push(name),
            Component::RootDir | Component::Prefix(_) => return false,
        }
    }
    true
}

#[cfg(unix)]
fn copy_link(root_from: &Path, root_to: &Path, from: &Path, to: &Path) -> Result<()> {
    let spelled = std::fs::read_link(from)
        .map_err(|_| RunnerError::new("the scratch copy could not be made"))?;
    let base = from.parent().unwrap_or(root_from);
    let joined = if spelled.is_absolute() {
        spelled.clone()
    } else {
        base.join(&spelled)
    };
    let Some(root_canon) = resolve_deepest_ancestor(root_from) else {
        return Ok(());
    };
    let Some(target_canon) = resolve_deepest_ancestor(&joined) else {
        return Ok(());
    };
    if let Ok(relative) = target_canon.strip_prefix(&root_canon) {
        let lexical_rel = settle_lexical(&joined)
            .strip_prefix(root_from)
            .ok()
            .map(|p| p.to_path_buf());
        let carried = if !spelled.is_absolute()
            && stays_within_root_lexically(root_from, base, &spelled)
            && lexical_rel.as_deref() == Some(relative)
        {
            spelled.clone()
        } else {
            root_to.join(relative)
        };
        std::os::unix::fs::symlink(&carried, to)
            .map_err(|_| RunnerError::new("the scratch copy could not be made"))?;
        return Ok(());
    }
    if target_canon.is_file() {
        std::fs::copy(&target_canon, to)
            .map_err(|_| RunnerError::new("the scratch copy could not be made"))?;
    }
    Ok(())
}

#[cfg(not(unix))]
fn copy_link(_root_from: &Path, _root_to: &Path, _from: &Path, _to: &Path) -> Result<()> {
    Ok(())
}

/// Write one mutant over its scratch target. A copied symlink
/// at the target is replaced, never written through, so the
/// link's target is never written, stated by PORT26-5.
fn write_mutant(target: &Path, source: &str) -> Result<()> {
    let is_link = target
        .symlink_metadata()
        .map(|meta| meta.file_type().is_symlink())
        .unwrap_or(false);
    if is_link {
        let _ = std::fs::remove_file(target);
    }
    std::fs::write(target, format!("{source}\n"))
        .map_err(|_| RunnerError::new("the mutant could not be written"))
}

/// Whether the interpreter can import pytest, probed once
/// with its streams standing null, the pre-flight reading
/// PORT26-3 states for the door.
pub fn pytest_importable(interpreter: &Path) -> bool {
    Command::new(interpreter)
        .args(["-c", "import pytest"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum RunOutcome {
    Passed,
    Failed,
    Timeout,
    Empty,
}

fn run_pytest(
    interpreter: &Path,
    project_copy: &Path,
    relative_test: &Path,
    timeout: Duration,
    item_name: Option<&str>,
) -> Result<RunOutcome> {
    let mut target = relative_posix(relative_test, Path::new(""));
    if target.is_empty() {
        target = relative_test.to_string_lossy().into_owned();
    }
    if let Some(item) = item_name {
        target = format!("{target}::{item}");
    }
    let mut child = Command::new(interpreter)
        .args(["-m", "pytest", "-q", "-p", "no:cacheprovider", &target])
        .current_dir(project_copy)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| RunnerError::new("the pytest run could not be started"))?;
    let deadline = Instant::now() + timeout;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                return Ok(match status.code() {
                    Some(0) => RunOutcome::Passed,
                    Some(5) => RunOutcome::Empty,
                    _ => RunOutcome::Failed,
                });
            }
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Ok(RunOutcome::Timeout);
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(_) => {
                return Err(RunnerError::new("the pytest run could not be read"));
            }
        }
    }
}

/// The progress lines of PORT29-5. The runner counts the
/// completed baseline readings and the completed mutant
/// readings of the analysis and prints one line per reading to
/// the error stream where that stream is a terminal, and
/// nothing where it is not.
struct Progress {
    enabled: bool,
    files: usize,
    baselines_done: AtomicUsize,
    mutant_total: AtomicUsize,
    mutants_done: AtomicUsize,
}

impl Progress {
    fn new(files: usize) -> Progress {
        Progress {
            enabled: std::io::stderr().is_terminal(),
            files,
            baselines_done: AtomicUsize::new(0),
            mutant_total: AtomicUsize::new(0),
            mutants_done: AtomicUsize::new(0),
        }
    }

    fn baseline_done(&self) {
        let done = self.baselines_done.fetch_add(1, Ordering::SeqCst) + 1;
        if self.enabled {
            eprintln!("ostensible: baseline {done} of {}", self.files);
        }
    }

    fn set_mutant_total(&self, total: usize) {
        self.mutant_total.store(total, Ordering::SeqCst);
    }

    fn mutant_done(&self) {
        let done = self.mutants_done.fetch_add(1, Ordering::SeqCst) + 1;
        if self.enabled {
            eprintln!(
                "ostensible: mutants {done} of {}",
                self.mutant_total.load(Ordering::SeqCst)
            );
        }
    }
}

/// Run the indexed units across at most the named number of
/// worker threads, returning every unit's value in the units'
/// own order. One worker runs every unit in order with no
/// thread standing over it.
fn run_units<T, F>(jobs: usize, count: usize, work: F) -> Vec<T>
where
    T: Send,
    F: Fn(usize) -> T + Sync,
{
    if jobs <= 1 || count <= 1 {
        return (0..count).map(work).collect();
    }
    let slots: Mutex<Vec<Option<T>>> = Mutex::new((0..count).map(|_| None).collect());
    let ticket = AtomicUsize::new(0);
    let workers = jobs.min(count);
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| loop {
                let index = ticket.fetch_add(1, Ordering::SeqCst);
                if index >= count {
                    break;
                }
                let value = work(index);
                slots.lock().expect("the unit slots stand")[index] = Some(value);
            });
        }
    });
    slots
        .into_inner()
        .expect("the unit slots stand")
        .into_iter()
        .map(|slot| slot.expect("every unit ran"))
        .collect()
}

/// Decode the entity spellings of an XML attribute value in
/// one pass, so a decoded spelling is never decoded twice.
fn decode_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        let Some(end) = after.find(';') else {
            out.push('&');
            rest = after;
            continue;
        };
        let decoded = match &after[..end] {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => None,
        };
        match decoded {
            Some(ch) => {
                out.push(ch);
                rest = &after[end + 1..];
            }
            None => {
                out.push('&');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

fn xml_attribute(tag: &str, name: &str) -> Option<String> {
    let needle = format!(" {name}=\"");
    let start = tag.find(&needle)? + needle.len();
    let end = tag[start..].find('"')? + start;
    Some(decode_entities(&tag[start..end]))
}

/// The collected cases of a batched run's JUnit report, each
/// standing as its class name, its case name, and whether the
/// case failed or errored, under the readings PORT29-1 states.
fn collected_cases(report: &str) -> Vec<(String, String, bool)> {
    let mut cases = Vec::new();
    let mut rest = report;
    while let Some(at) = rest.find("<testcase") {
        let after = &rest[at..];
        let Some(close) = after.find('>') else { break };
        let tag = &after[..close];
        let mut advance = close + 1;
        let mut failed = false;
        if !tag.ends_with('/') {
            if let Some(end) = after[close + 1..].find("</testcase>") {
                let body = &after[close + 1..close + 1 + end];
                failed = body.contains("<failure") || body.contains("<error");
                advance = close + 1 + end + "</testcase>".len();
            }
        }
        if let (Some(classname), Some(name)) =
            (xml_attribute(tag, "classname"), xml_attribute(tag, "name"))
        {
            cases.push((classname, name, failed));
        }
        rest = &after[advance..];
    }
    cases
}

/// One item's outcome from the cases of its file's batched
/// run. A case carrying a failure or an error reads failed, a
/// parametrized item reads over all its cases together, and
/// an item carrying no case reads failed, as PORT29-1 states.
fn item_outcome(cases: &[(String, String, bool)], module: &str, item: &str) -> RunOutcome {
    let (class, leaf) = match item.rsplit_once("::") {
        Some((class, leaf)) => (Some(class), leaf),
        None => (None, item),
    };
    let wanted = match class {
        Some(class) => format!("{module}.{class}"),
        None => module.to_string(),
    };
    let mut matched = false;
    for (classname, name, failed) in cases {
        if *classname != wanted {
            continue;
        }
        let is_case = name == leaf
            || name
                .strip_prefix(leaf)
                .map(|rest| rest.starts_with('['))
                .unwrap_or(false);
        if is_case {
            matched = true;
            if *failed {
                return RunOutcome::Failed;
            }
        }
    }
    if matched {
        RunOutcome::Passed
    } else {
        RunOutcome::Failed
    }
}

/// The batched run of PORT29-1 and PORT29-2. One pytest run
/// over the whole test file in its scratch copy, the JUnit
/// report written beside the copy, and one outcome per item
/// read from the report. The deadline stands at the timeout
/// multiplied by the number of items the run carries, and a
/// run that meets it reads timed out against every item.
fn run_batched(
    interpreter: &Path,
    project_copy: &Path,
    report_file: &Path,
    relative_test: &Path,
    timeout: Duration,
    items: &[String],
) -> Result<Vec<RunOutcome>> {
    let mut target = relative_posix(relative_test, Path::new(""));
    if target.is_empty() {
        target = relative_test.to_string_lossy().into_owned();
    }
    let report_arg = format!("--junitxml={}", report_file.to_string_lossy());
    let mut child = Command::new(interpreter)
        .args([
            "-m",
            "pytest",
            "-q",
            "-p",
            "no:cacheprovider",
            &report_arg,
            &target,
        ])
        .current_dir(project_copy)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| RunnerError::new("the pytest run could not be started"))?;
    let scaled = timeout
        .checked_mul(items.len().max(1) as u32)
        .unwrap_or(timeout);
    let deadline = Instant::now() + scaled;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Ok(vec![RunOutcome::Timeout; items.len()]);
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(_) => return Err(RunnerError::new("the pytest run could not be read")),
        }
    }
    let report = match std::fs::read_to_string(report_file) {
        Ok(text) => text,
        Err(_) => return Ok(vec![RunOutcome::Failed; items.len()]),
    };
    let cases = collected_cases(&report);
    if cases.is_empty() {
        return Ok(vec![RunOutcome::Failed; items.len()]);
    }
    let module = target
        .strip_suffix(".py")
        .unwrap_or(&target)
        .replace('/', ".");
    Ok(items
        .iter()
        .map(|item| item_outcome(&cases, &module, item))
        .collect())
}

/// One mutant a unit of the analysis runs, standing with the
/// source it rewrites and the spelling its outcomes carry.
struct MutantJob {
    relative_source: PathBuf,
    source_path: String,
    mutant: Mutant,
}

/// The mutants of one test file over its paired sources, in
/// the standing order of the sources and of the generation.
fn file_mutants(test_file: &Path, sources: &[PathBuf], project: &Path) -> Result<Vec<MutantJob>> {
    let mut jobs = Vec::new();
    for source_file in paired_sources(test_file, sources) {
        let relative_source = source_file.strip_prefix(project).unwrap_or(&source_file);
        let Ok(text) = read_text(&source_file) else {
            continue;
        };
        let Ok(generated) = generate_mutants(&text) else {
            continue;
        };
        for mutant in generated {
            jobs.push(MutantJob {
                relative_source: relative_source.to_path_buf(),
                source_path: relative_posix(relative_source, Path::new("")),
                mutant,
            });
        }
    }
    Ok(jobs)
}

/// The baseline reading of one test file, the per item
/// outcomes of its batched run where the file carries
/// selectable items, and the whole file outcome where it
/// carries none.
enum Baseline {
    Items(Vec<RunOutcome>),
    Whole(RunOutcome),
}

/// One mutant reading of one test file, under the same two
/// shapes as its baseline.
enum MutantRun {
    Items(Vec<RunOutcome>),
    Whole(RunOutcome),
}

/// The standing facts every unit of an analysis runs under,
/// the project and its governing file, the timeout, the
/// interpreter, and the progress the units report into.
struct UnitContext<'a> {
    project: &'a Path,
    governing_file: Option<&'a Path>,
    timeout: Duration,
    interpreter: &'a Path,
    progress: &'a Progress,
}

fn baseline_unit(context: &UnitContext, test_file: &Path, items: &[String]) -> Result<Baseline> {
    let relative_test = test_file.strip_prefix(context.project).unwrap_or(test_file);
    let (scratch, copy) = copy_project(context.project, context.governing_file)?;
    let outcome = if items.is_empty() {
        run_pytest(
            context.interpreter,
            &copy,
            relative_test,
            context.timeout,
            None,
        )
        .map(Baseline::Whole)
    } else {
        let report = scratch.join("outcomes.xml");
        run_batched(
            context.interpreter,
            &copy,
            &report,
            relative_test,
            context.timeout,
            items,
        )
        .map(Baseline::Items)
    };
    let _ = std::fs::remove_dir_all(&scratch);
    context.progress.baseline_done();
    outcome
}

fn mutant_unit(
    context: &UnitContext,
    test_file: &Path,
    items: &[String],
    job: &MutantJob,
) -> Result<MutantRun> {
    let relative_test = test_file.strip_prefix(context.project).unwrap_or(test_file);
    let (scratch, copy) = copy_project(context.project, context.governing_file)?;
    let outcome = (|| -> Result<MutantRun> {
        write_mutant(&copy.join(&job.relative_source), &job.mutant.source)?;
        if items.is_empty() {
            run_pytest(
                context.interpreter,
                &copy,
                relative_test,
                context.timeout,
                None,
            )
            .map(MutantRun::Whole)
        } else {
            let report = scratch.join("outcomes.xml");
            run_batched(
                context.interpreter,
                &copy,
                &report,
                relative_test,
                context.timeout,
                items,
            )
            .map(MutantRun::Items)
        }
    })();
    let _ = std::fs::remove_dir_all(&scratch);
    context.progress.mutant_done();
    outcome
}

/// Analyse one project directory and return the full analysis,
/// as the Python machinery returns it.
pub fn analyse_project(
    project: &Path,
    timeout_seconds: f64,
    interpreter: &Path,
) -> Result<Analysis> {
    analyse_project_with_jobs(project, timeout_seconds, interpreter, 1)
}

fn relative_ancestor_label(project: &Path, ancestor: &Path) -> String {
    let mut steps = 0usize;
    let mut cursor = project;
    while let Some(parent) = cursor.parent() {
        steps += 1;
        if parent == ancestor {
            return vec![".."; steps].join("/");
        }
        cursor = parent;
    }
    if let Ok(canon_ancestor) = std::fs::canonicalize(ancestor) {
        if canon_ancestor == project {
            return "project root".to_string();
        }
        let mut canon_steps = 0usize;
        let mut canon_cursor = project;
        while let Some(parent) = canon_cursor.parent() {
            canon_steps += 1;
            if parent == canon_ancestor {
                return vec![".."; canon_steps].join("/");
            }
            canon_cursor = parent;
        }
    }
    "..".to_string()
}

/// Analyse one project directory across at most the named
/// number of worker threads, the surface PORT29-4 states
/// beside analyse_project, which stands as its one worker
/// reading. A worker count of zero reads as one, and the
/// assembled analysis stands identical at every count.
pub fn analyse_project_with_jobs(
    project: &Path,
    timeout_seconds: f64,
    interpreter: &Path,
    jobs: usize,
) -> Result<Analysis> {
    let jobs = jobs.max(1);
    let project = std::fs::canonicalize(project)
        .map_err(|_| RunnerError::new("the project could not be read"))?;
    let timeout = Duration::from_secs_f64(timeout_seconds.max(0.0));
    let (settings, source_file) = load_collection_settings_with_source(&project);
    let mut governing_file: Option<PathBuf> = None;
    let mut settings_source: Option<String> = None;
    if let Some(found) = &source_file {
        let parent = found.parent().map(|parent| parent.to_path_buf());
        if parent.as_deref() != Some(project.as_path()) {
            governing_file = Some(found.clone());
        }
        if !settings.non_defaults().is_empty() {
            settings_source = Some(match parent {
                Some(parent) if parent == project => "project root".to_string(),
                Some(parent) => relative_ancestor_label(&project, &parent),
                None => "project root".to_string(),
            });
        }
    }
    let (discovered_tests, sources) = discover(&project, &settings)?;

    let mut static_findings = Vec::new();
    let mut test_files: Vec<PathBuf> = Vec::new();
    let mut prepared: Vec<(String, Vec<String>)> = Vec::new();
    for test_file in &discovered_tests {
        let Ok(source_text) = read_text(test_file) else {
            continue;
        };
        let Ok(items) = selectable_test_items(&source_text, Some(&settings)) else {
            continue;
        };
        let display = relative_posix(test_file, &project);
        let chain = conftest_chain(&project, test_file)?;
        let Ok(findings) = scan_file(test_file, &display, Some(&settings), Some(&chain)) else {
            continue;
        };
        static_findings.extend(findings);
        test_files.push(test_file.clone());
        prepared.push((source_text, items));
    }

    let progress = Progress::new(test_files.len());
    let context = UnitContext {
        project: &project,
        governing_file: governing_file.as_deref(),
        timeout,
        interpreter,
        progress: &progress,
    };
    let baselines = run_units(jobs, test_files.len(), |index| {
        baseline_unit(&context, &test_files[index], &prepared[index].1)
    });
    let mut baselines: Vec<Baseline> = {
        let mut taken = Vec::new();
        for baseline in baselines {
            taken.push(baseline?);
        }
        taken
    };

    let mut mutants_per_file: Vec<Vec<MutantJob>> = Vec::new();
    let mut units: Vec<(usize, usize)> = Vec::new();
    for (index, baseline) in baselines.iter().enumerate() {
        let runs = match baseline {
            Baseline::Items(outcomes) => outcomes.contains(&RunOutcome::Passed),
            Baseline::Whole(outcome) => *outcome == RunOutcome::Passed,
        };
        let jobs_for_file = if runs {
            file_mutants(&test_files[index], &sources, &project)?
        } else {
            Vec::new()
        };
        for mutant_index in 0..jobs_for_file.len() {
            units.push((index, mutant_index));
        }
        mutants_per_file.push(jobs_for_file);
    }
    progress.set_mutant_total(units.len());
    let unit_runs = run_units(jobs, units.len(), |unit| {
        let (index, mutant_index) = units[unit];
        mutant_unit(
            &context,
            &test_files[index],
            &prepared[index].1,
            &mutants_per_file[index][mutant_index],
        )
    });
    let mut unit_runs: Vec<Option<MutantRun>> = {
        let mut taken = Vec::new();
        for run in unit_runs {
            taken.push(Some(run?));
        }
        taken
    };
    let mut unit_of: Vec<Vec<Option<usize>>> = mutants_per_file
        .iter()
        .map(|jobs_for_file| vec![None; jobs_for_file.len()])
        .collect();
    for (slot, (index, mutant_index)) in units.iter().enumerate() {
        unit_of[*index][*mutant_index] = Some(slot);
    }

    let mut verdicts: Vec<FileVerdict> = Vec::new();
    for (index, test_file) in test_files.iter().enumerate() {
        let relative_test = test_file.strip_prefix(&project).unwrap_or(test_file);
        let (source_text, items) = &prepared[index];
        let baseline = std::mem::replace(&mut baselines[index], Baseline::Whole(RunOutcome::Empty));
        match baseline {
            Baseline::Whole(whole) => {
                let (baseline_ok, no_tests) = match whole {
                    RunOutcome::Empty => (false, true),
                    RunOutcome::Passed => (true, false),
                    _ => (false, false),
                };
                let mut outcomes: Vec<MutantOutcome> = Vec::new();
                if whole == RunOutcome::Passed {
                    for (mutant_index, job) in mutants_per_file[index].iter().enumerate() {
                        let slot = unit_of[index][mutant_index].expect("the unit stands");
                        let run = unit_runs[slot].take().expect("the unit ran");
                        if let MutantRun::Whole(outcome) = run {
                            outcomes.push(MutantOutcome {
                                source_path: job.source_path.clone(),
                                mutant: job.mutant.clone(),
                                killed: outcome == RunOutcome::Failed,
                                timed_out: outcome == RunOutcome::Timeout,
                            });
                        }
                    }
                }
                verdicts.push(FileVerdict {
                    path: relative_posix(relative_test, Path::new("")),
                    test_functions: Vec::new(),
                    baseline_ok,
                    outcomes,
                    functions: Vec::new(),
                    whole_file: true,
                    no_tests,
                    partial_selection: false,
                });
            }
            Baseline::Items(base_outcomes) => {
                let mut function_verdicts: Vec<FunctionVerdict> = items
                    .iter()
                    .zip(base_outcomes.iter())
                    .map(|(name, outcome)| FunctionVerdict {
                        name: name.clone(),
                        baseline_ok: *outcome == RunOutcome::Passed,
                        outcomes: Vec::new(),
                        baseline_timed_out: *outcome == RunOutcome::Timeout,
                    })
                    .collect();
                for (mutant_index, job) in mutants_per_file[index].iter().enumerate() {
                    let slot = unit_of[index][mutant_index].expect("the unit stands");
                    let run = unit_runs[slot].take().expect("the unit ran");
                    if let MutantRun::Items(outcomes) = run {
                        for (function_index, function) in function_verdicts.iter_mut().enumerate() {
                            if !function.baseline_ok {
                                continue;
                            }
                            let outcome = outcomes[function_index];
                            function.outcomes.push(MutantOutcome {
                                source_path: job.source_path.clone(),
                                mutant: job.mutant.clone(),
                                killed: outcome == RunOutcome::Failed,
                                timed_out: outcome == RunOutcome::Timeout,
                            });
                        }
                    }
                }
                let baseline_ok = function_verdicts.iter().any(|item| item.baseline_ok);
                let outcomes = aggregate_outcomes(&function_verdicts);
                let partial_selection =
                    has_unselected_test_shapes(source_text, items, Some(&settings))
                        .map_err(|refusal| RunnerError::new(&refusal.message))?;
                verdicts.push(FileVerdict {
                    path: relative_posix(relative_test, Path::new("")),
                    test_functions: items.clone(),
                    baseline_ok,
                    outcomes,
                    functions: function_verdicts,
                    whole_file: false,
                    no_tests: false,
                    partial_selection,
                });
            }
        }
    }

    Ok(Analysis {
        project: project
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default(),
        static_findings,
        verdicts,
        collection_settings: settings.non_defaults(),
        settings_source,
    })
}
