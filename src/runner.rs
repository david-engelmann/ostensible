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
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;
#[cfg(unix)]
use std::sync::Once;
use std::time::{Duration, Instant};

use crate::model::{
    aggregate_outcomes, Analysis, FileVerdict, FunctionVerdict, Mutant, MutantOutcome, SkippedFile,
};
use crate::mutations::generate_mutants;
use crate::pyast::{Stmt, StmtKind};
use crate::pyparse::parse_module;
use crate::pyscan::scan_file;
use crate::pyselect::{has_unselected_test_shapes, selectable_test_items};
use crate::settings::{
    file_matches, folder_source, load_collection_settings_with_source, CollectionSettings,
};

/// Options governing scoping, parallelism, wall-clock budget, static-only mode, and extra pytest flags.
#[derive(Debug, Clone, Default)]
pub struct AnalysisOptions {
    pub jobs: usize,
    pub budget_seconds: Option<f64>,
    pub changed_base: Option<String>,
    pub test_files: Vec<PathBuf>,
    pub pytest_args: Vec<String>,
    pub static_only: bool,
}

const MAX_TRACKED_PGIDS: usize = 256;
static ACTIVE_PGIDS: [AtomicI32; MAX_TRACKED_PGIDS] =
    [const { AtomicI32::new(0) }; MAX_TRACKED_PGIDS];
static INTERRUPTED_SIGNAL: AtomicI32 = AtomicI32::new(0);
static ACTIVE_SCRATCH_DIRS: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
#[cfg(unix)]
static SIGNAL_INIT: Once = Once::new();

#[cfg(unix)]
mod sys_signals {
    pub const ESRCH: i32 = 3;
    pub const SIGINT: i32 = 2;
    pub const SIGKILL: i32 = 9;
    pub const SIGTERM: i32 = 15;

    extern "C" {
        pub fn kill(pid: i32, sig: i32) -> i32;
        pub fn signal(sig: i32, handler: extern "C" fn(i32)) -> usize;
    }
}

#[cfg(target_os = "linux")]
mod linux_pdeath {
    pub const PR_SET_PDEATHSIG: i32 = 1;
    pub const SIGKILL: usize = 9;

    extern "C" {
        pub fn prctl(option: i32, arg2: usize, arg3: usize, arg4: usize, arg5: usize) -> i32;
        pub fn getppid() -> i32;
        pub fn _exit(status: i32) -> !;
    }
}

#[cfg(unix)]
extern "C" fn handle_termination_signal(sig: i32) {
    let _ = INTERRUPTED_SIGNAL.compare_exchange(0, sig, Ordering::SeqCst, Ordering::SeqCst);
    for slot in &ACTIVE_PGIDS {
        let pgid = slot.load(Ordering::SeqCst);
        if pgid > 0 {
            // SAFETY: kill(-pgid, SIGKILL) is async-signal-safe per POSIX.
            unsafe {
                sys_signals::kill(-pgid, sys_signals::SIGKILL);
            }
        }
    }
}

/// Install zero-dependency `SIGINT` and `SIGTERM` process-group teardown handlers on Unix.
pub fn install_signal_handlers() {
    #[cfg(unix)]
    SIGNAL_INIT.call_once(|| {
        // SAFETY: handle_termination_signal is an extern "C" async-signal-safe handler.
        unsafe {
            sys_signals::signal(sys_signals::SIGINT, handle_termination_signal);
            sys_signals::signal(sys_signals::SIGTERM, handle_termination_signal);
        }
    });
}

/// Return the signal number that interrupted the active run, if any.
pub fn interrupted_signal() -> Option<i32> {
    let sig = INTERRUPTED_SIGNAL.load(Ordering::SeqCst);
    if sig == 0 {
        None
    } else {
        Some(sig)
    }
}

fn kill_pgid(pgid: i32) {
    #[cfg(unix)]
    if pgid > 0 {
        // SAFETY: sending SIGKILL to a process group owned by our spawned child.
        unsafe {
            sys_signals::kill(-pgid, sys_signals::SIGKILL);
        }
    }
    #[cfg(not(unix))]
    let _ = pgid;
}

fn register_pgid(pgid: i32) -> Option<usize> {
    if pgid <= 0 {
        return None;
    }
    for (idx, slot) in ACTIVE_PGIDS.iter().enumerate() {
        if slot
            .compare_exchange(0, pgid, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
        {
            return Some(idx);
        }
    }
    None
}

fn unregister_pgid(slot: Option<usize>, pgid: i32) {
    if let Some(idx) = slot {
        let _ = ACTIVE_PGIDS[idx].compare_exchange(pgid, 0, Ordering::SeqCst, Ordering::SeqCst);
    }
}

/// Kill any still-registered child process groups and remove any active scratch directories.
pub fn cleanup_active_resources() {
    for slot in &ACTIVE_PGIDS {
        let pgid = slot.swap(0, Ordering::SeqCst);
        if pgid > 0 {
            kill_pgid(pgid);
        }
    }
    if let Ok(mut dirs) = ACTIVE_SCRATCH_DIRS.lock() {
        let paths: Vec<PathBuf> = dirs.drain(..).collect();
        drop(dirs);
        for dir in paths {
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}

/// Sweep orphaned `ostensible-<pid>-<seq>` temp directories belonging to dead Unix processes.
pub fn sweep_stale_scratch_dirs() {
    sweep_stale_scratch_dirs_in(&std::env::temp_dir(), None);
}

fn sweep_stale_scratch_dirs_in(temp_root: &Path, protected_project: Option<&Path>) {
    #[cfg(unix)]
    {
        let my_pid = std::process::id() as i32;
        let Ok(entries) = std::fs::read_dir(temp_root) else {
            return;
        };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if !kind.is_dir() {
                continue;
            }
            let name = entry.file_name();
            let Some(name_str) = name.to_str() else {
                continue;
            };
            let Some(rest) = name_str.strip_prefix("ostensible-") else {
                continue;
            };
            let Some((pid_part, seq_part)) = rest.split_once('-') else {
                continue;
            };
            if pid_part.is_empty()
                || seq_part.is_empty()
                || !pid_part.bytes().all(|b| b.is_ascii_digit())
                || !seq_part.bytes().all(|b| b.is_ascii_digit())
            {
                continue;
            }
            let Ok(pid) = pid_part.parse::<i32>() else {
                continue;
            };
            if pid <= 0 || pid == my_pid {
                continue;
            }
            if let Some(protected) = protected_project {
                if let Ok(canon_entry) = std::fs::canonicalize(entry.path()) {
                    if protected.starts_with(&canon_entry) {
                        continue;
                    }
                }
            }
            // SAFETY: kill(pid, 0) probes whether the owning pid still exists without delivering a signal.
            let alive = unsafe { sys_signals::kill(pid, 0) == 0 };
            if !alive && std::io::Error::last_os_error().raw_os_error() == Some(sys_signals::ESRCH)
            {
                let _ = std::fs::remove_dir_all(entry.path());
            }
        }
    }
    #[cfg(not(unix))]
    let _ = (temp_root, protected_project);
}

struct ScratchGuard {
    path: PathBuf,
}

impl ScratchGuard {
    fn register(path: PathBuf) -> Self {
        if let Ok(mut dirs) = ACTIVE_SCRATCH_DIRS.lock() {
            dirs.push(path.clone());
        }
        Self { path }
    }
}

impl Drop for ScratchGuard {
    fn drop(&mut self) {
        if let Ok(mut dirs) = ACTIVE_SCRATCH_DIRS.lock() {
            dirs.retain(|existing| existing != &self.path);
        }
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

struct ChildGuard {
    child: std::process::Child,
    pgid: i32,
    slot: Option<usize>,
    exited: bool,
}

impl ChildGuard {
    fn new(child: std::process::Child) -> Self {
        let pgid = i32::try_from(child.id()).unwrap_or(0);
        let slot = register_pgid(pgid);
        let guard = Self {
            child,
            pgid,
            slot,
            exited: false,
        };
        if interrupted_signal().is_some() {
            kill_pgid(guard.pgid);
        }
        guard
    }

    fn terminate(&mut self) {
        if !self.exited {
            kill_pgid(self.pgid);
            let _ = self.child.kill();
            let _ = self.child.wait();
            self.exited = true;
            unregister_pgid(self.slot, self.pgid);
        }
    }
}

impl Drop for ChildGuard {
    fn drop(&mut self) {
        if !self.exited {
            kill_pgid(self.pgid);
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
        unregister_pgid(self.slot, self.pgid);
    }
}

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

/// The closed reason vocabulary of the skipped files record
/// under PORT33-1, the port's own refusal wording naming the
/// standing refusal causes.
const SKIPPED_NOT_READ: &str = "the file could not be read";
const SKIPPED_NOT_UTF8: &str = "the file does not decode as UTF-8";
const SKIPPED_PARSER: &str = "the parser refuses the file";
const SKIPPED_SCANNER: &str = "the scanner refuses the file";

/// Record one file set aside, under PORT33-2. A file stands
/// in the record once, under the first cause that set it
/// aside, so a later site meeting the same file adds nothing.
/// The record carries each entry's native project relative
/// path beside the entry, so the final ordering can compare
/// the native paths discovery returns, under PORT34-1, while
/// the entry itself carries the display spelling PORT33-1
/// states, the spelling the dedupe above stands on.
fn record_skipped(
    record: &mut Vec<(PathBuf, SkippedFile)>,
    path: &Path,
    project: &Path,
    reason: &str,
) {
    let display = relative_posix(path, project);
    if record.iter().any(|(_, entry)| entry.path == display) {
        return;
    }
    let native = path.strip_prefix(project).unwrap_or(path).to_path_buf();
    record.push((
        native,
        SkippedFile {
            path: display,
            reason: reason.to_string(),
        },
    ));
}

/// Read a file's text for a site that sets the file aside on
/// a refusal, classifying the refusal as the could not be
/// read cause or the does not decode cause of PORT33-1, on
/// the two wordings read_text itself refuses under.
fn read_text_classified(path: &Path) -> std::result::Result<String, &'static str> {
    read_text(path).map_err(|error| {
        if error.message == SKIPPED_NOT_UTF8 {
            SKIPPED_NOT_UTF8
        } else {
            SKIPPED_NOT_READ
        }
    })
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

fn conftest_chain(
    project: &Path,
    test_file: &Path,
    skipped: &mut Vec<(PathBuf, SkippedFile)>,
) -> Result<Vec<String>> {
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
            match read_text_classified(&candidate) {
                Ok(source) => {
                    if crate::pyscan::scan_source(
                        "",
                        "conftest.py",
                        None,
                        Some(std::slice::from_ref(&source)),
                    )
                    .is_ok()
                    {
                        sources.push(source);
                    } else {
                        record_skipped(skipped, &candidate, project, SKIPPED_SCANNER);
                    }
                }
                Err(reason) => record_skipped(skipped, &candidate, project, reason),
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

fn copy_project(project: &Path, governing_file: Option<&Path>) -> Result<(ScratchGuard, PathBuf)> {
    let serial = COPY_COUNTER.fetch_add(1, Ordering::SeqCst);
    let scratch = std::env::temp_dir().join(format!("ostensible-{}-{serial}", std::process::id()));
    let guard = ScratchGuard::register(scratch.clone());
    let target = scratch.join("project");
    copy_tree(project, &target, project, &target)?;
    if let Some(governing) = governing_file {
        let name = governing
            .file_name()
            .map(|name| name.to_os_string())
            .unwrap_or_default();
        std::fs::copy(governing, scratch.join(name))
            .map_err(|_| RunnerError::new("the governing source could not be copied"))?;
    }
    Ok((guard, target))
}

fn copy_tree(root_from: &Path, root_to: &Path, from: &Path, to: &Path) -> Result<()> {
    if interrupted_signal().is_some() {
        return Err(RunnerError::new("interrupted by signal"));
    }
    std::fs::create_dir_all(to)
        .map_err(|_| RunnerError::new("the scratch copy could not be made"))?;
    let entries = std::fs::read_dir(from)
        .map_err(|_| RunnerError::new("the scratch copy could not be made"))?;
    for entry in entries {
        if interrupted_signal().is_some() {
            return Err(RunnerError::new("interrupted by signal"));
        }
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
#[cfg(unix)]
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
    BudgetExhausted,
    Empty,
}

fn spawn_pytest_process(
    interpreter: &Path,
    project_copy: &Path,
    pytest_args: &[String],
    extra: &[&str],
) -> Result<ChildGuard> {
    let mut cmd = Command::new(interpreter);
    cmd.args(["-m", "pytest", "-q", "-p", "no:cacheprovider"])
        .args(pytest_args)
        .args(extra)
        .current_dir(project_copy)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
        #[cfg(target_os = "linux")]
        {
            let parent_pid = std::process::id() as i32;
            // SAFETY: pre_exec invokes only async-signal-safe syscalls between fork and exec.
            unsafe {
                cmd.pre_exec(move || {
                    if linux_pdeath::prctl(
                        linux_pdeath::PR_SET_PDEATHSIG,
                        linux_pdeath::SIGKILL,
                        0,
                        0,
                        0,
                    ) != 0
                    {
                        return Err(std::io::Error::last_os_error());
                    }
                    if linux_pdeath::getppid() != parent_pid {
                        linux_pdeath::_exit(1);
                    }
                    Ok(())
                });
            }
        }
    }
    let child = cmd
        .spawn()
        .map_err(|_| RunnerError::new("the pytest run could not be started"))?;
    Ok(ChildGuard::new(child))
}

enum WaitStatus {
    Exited(std::process::ExitStatus),
    TimedOut,
}

fn wait_child_bounded(guard: &mut ChildGuard, timeout: Duration) -> Result<WaitStatus> {
    let deadline = Instant::now() + timeout;
    loop {
        if interrupted_signal().is_some() {
            guard.terminate();
            return Err(RunnerError::new("interrupted by signal"));
        }
        match guard.child.try_wait() {
            Ok(Some(status)) => {
                guard.exited = true;
                unregister_pgid(guard.slot, guard.pgid);
                return Ok(WaitStatus::Exited(status));
            }
            Ok(None) => {
                if Instant::now() >= deadline {
                    guard.terminate();
                    return Ok(WaitStatus::TimedOut);
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(_) => {
                guard.terminate();
                return Err(RunnerError::new("the pytest run could not be read"));
            }
        }
    }
}

fn run_pytest(
    interpreter: &Path,
    project_copy: &Path,
    relative_test: &Path,
    timeout: Duration,
    item_name: Option<&str>,
    pytest_args: &[String],
) -> Result<RunOutcome> {
    let mut target = relative_posix(relative_test, Path::new(""));
    if target.is_empty() {
        target = relative_test.to_string_lossy().into_owned();
    }
    if let Some(item) = item_name {
        target = format!("{target}::{item}");
    }
    let mut guard = spawn_pytest_process(interpreter, project_copy, pytest_args, &[&target])?;
    match wait_child_bounded(&mut guard, timeout)? {
        WaitStatus::Exited(status) => Ok(match status.code() {
            Some(0) => RunOutcome::Passed,
            Some(5) => RunOutcome::Empty,
            _ => RunOutcome::Failed,
        }),
        WaitStatus::TimedOut => Ok(RunOutcome::Timeout),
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
                if interrupted_signal().is_some() {
                    break;
                }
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
        .enumerate()
        .map(|(idx, slot)| slot.unwrap_or_else(|| work(idx)))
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

/// The batched run of PORT29-1 and PORT29-2 as amended by PORT31-1.
/// One pytest run over the whole test file in its scratch copy,
/// the JUnit report written beside the copy, and one outcome per item
/// read from the report. The deadline stands strictly at the single
/// per-file timeout, and a run that meets it reads timed out against every item.
fn run_batched(
    interpreter: &Path,
    project_copy: &Path,
    report_file: &Path,
    relative_test: &Path,
    timeout: Duration,
    items: &[String],
    pytest_args: &[String],
) -> Result<Vec<RunOutcome>> {
    let mut target = relative_posix(relative_test, Path::new(""));
    if target.is_empty() {
        target = relative_test.to_string_lossy().into_owned();
    }
    let report_arg = format!("--junitxml={}", report_file.to_string_lossy());
    let mut guard = spawn_pytest_process(
        interpreter,
        project_copy,
        pytest_args,
        &[&report_arg, &target],
    )?;
    match wait_child_bounded(&mut guard, timeout)? {
        WaitStatus::Exited(_) => {}
        WaitStatus::TimedOut => return Ok(vec![RunOutcome::Timeout; items.len()]),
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

/// Collect relative source module candidates statically imported by `source_text`.
fn collect_stmt_imports(stmts: &[Stmt], out: &mut Vec<(u32, Option<String>, Vec<String>)>) {
    for stmt in stmts {
        match &stmt.kind {
            StmtKind::Import { names } => {
                out.push((
                    0,
                    None,
                    names.iter().map(|alias| alias.name.clone()).collect(),
                ));
            }
            StmtKind::ImportFrom {
                module,
                names,
                level,
            } => {
                out.push((
                    *level,
                    module.clone(),
                    names.iter().map(|alias| alias.name.clone()).collect(),
                ));
            }
            StmtKind::FuncDef { body, .. }
            | StmtKind::ClassDef { body, .. }
            | StmtKind::With { body, .. } => collect_stmt_imports(body, out),
            StmtKind::For { body, orelse, .. }
            | StmtKind::While { body, orelse, .. }
            | StmtKind::If { body, orelse, .. } => {
                collect_stmt_imports(body, out);
                collect_stmt_imports(orelse, out);
            }
            StmtKind::Try {
                body,
                handlers,
                orelse,
                finalbody,
                ..
            } => {
                collect_stmt_imports(body, out);
                for handler in handlers {
                    collect_stmt_imports(&handler.body, out);
                }
                collect_stmt_imports(orelse, out);
                collect_stmt_imports(finalbody, out);
            }
            StmtKind::Match { cases, .. } => {
                for case in cases {
                    collect_stmt_imports(&case.body, out);
                }
            }
            _ => {}
        }
    }
}

fn candidate_import_modules(
    project: &Path,
    test_file: &Path,
    source_text: &str,
    conftest_sources: &[String],
) -> Vec<String> {
    let mut raw_imports = Vec::new();
    if let Ok(module) = parse_module(source_text) {
        collect_stmt_imports(&module.body, &mut raw_imports);
    }
    for supply in conftest_sources {
        if let Ok(module) = parse_module(supply) {
            collect_stmt_imports(&module.body, &mut raw_imports);
        }
    }
    let test_pkg_parts: Vec<String> = test_file
        .parent()
        .and_then(|p| p.strip_prefix(project).ok())
        .map(|rel| {
            rel.components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();

    let mut candidates = Vec::new();
    for (level, module, names) in raw_imports {
        if level == 0 {
            if let Some(mod_name) = module {
                candidates.push(mod_name.clone());
                for alias in names {
                    if alias != "*" {
                        candidates.push(format!("{mod_name}.{alias}"));
                    }
                }
            } else {
                for alias in names {
                    candidates.push(alias);
                }
            }
        } else {
            let climb = (level as usize).saturating_sub(1);
            let keep = test_pkg_parts.len().saturating_sub(climb);
            let prefix = test_pkg_parts[..keep].join(".");
            match (prefix.is_empty(), module) {
                (true, Some(m)) => {
                    candidates.push(m.clone());
                    for alias in names {
                        if alias != "*" {
                            candidates.push(format!("{m}.{alias}"));
                        }
                    }
                }
                (false, Some(m)) => {
                    let full = format!("{prefix}.{m}");
                    candidates.push(full.clone());
                    for alias in names {
                        if alias != "*" {
                            candidates.push(format!("{full}.{alias}"));
                        }
                    }
                }
                (true, None) => {
                    for alias in names {
                        if alias != "*" {
                            candidates.push(alias);
                        }
                    }
                }
                (false, None) => {
                    for alias in names {
                        if alias != "*" {
                            candidates.push(format!("{prefix}.{alias}"));
                        }
                    }
                }
            }
        }
    }
    candidates
}

fn source_module_names(project: &Path, source_file: &Path) -> Vec<String> {
    let rel = relative_posix(source_file, project);
    let no_ext = rel.strip_suffix(".py").unwrap_or(&rel);
    let mut names = vec![no_ext.replace('/', ".")];
    if let Some(pkg) = no_ext.strip_suffix("/__init__") {
        names.push(pkg.replace('/', "."));
    }
    names
}

fn imported_sources(
    project: &Path,
    test_file: &Path,
    source_text: &str,
    conftest_sources: &[String],
    sources: &[PathBuf],
) -> Vec<PathBuf> {
    let imported = candidate_import_modules(project, test_file, source_text, conftest_sources);
    let matched: Vec<PathBuf> = sources
        .iter()
        .filter(|source_file| {
            let mod_names = source_module_names(project, source_file);
            imported.iter().any(|cand| {
                mod_names.iter().any(|m| {
                    m == cand
                        || m.ends_with(&format!(".{cand}"))
                        || cand.starts_with(&format!("{m}."))
                })
            })
        })
        .cloned()
        .collect();
    if !matched.is_empty() {
        return matched;
    }
    // Fail-safe fallback for unparsed dynamic imports or custom layouts: try stem match, then all sources.
    let stem = test_file
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let wanted = if let Some(rest) = stem.strip_prefix("test_") {
        Some(rest.to_string())
    } else {
        stem.strip_suffix("_test.py")
            .map(|rest| format!("{rest}.py"))
    };
    if let Some(wanted_name) = wanted {
        let stem_matched: Vec<PathBuf> = sources
            .iter()
            .filter(|path| {
                path.file_name()
                    .map(|name| name.to_string_lossy() == wanted_name)
                    .unwrap_or(false)
            })
            .cloned()
            .collect();
        if !stem_matched.is_empty() {
            return stem_matched;
        }
    }
    sources.to_vec()
}

/// The mutants of one test file over its paired (or statically imported) sources.
fn file_mutants(
    test_file: &Path,
    sources: &[PathBuf],
    project: &Path,
    scoped_imports: Option<(&str, &[String])>,
    skipped: &mut Vec<(PathBuf, SkippedFile)>,
) -> Result<Vec<MutantJob>> {
    let selected_sources = match scoped_imports {
        Some((source_text, chain)) => {
            imported_sources(project, test_file, source_text, chain, sources)
        }
        None => paired_sources(test_file, sources),
    };
    let mut jobs = Vec::new();
    for source_file in selected_sources {
        let relative_source = source_file.strip_prefix(project).unwrap_or(&source_file);
        let text = match read_text_classified(&source_file) {
            Ok(text) => text,
            Err(reason) => {
                record_skipped(skipped, &source_file, project, reason);
                continue;
            }
        };
        let Ok(generated) = generate_mutants(&text) else {
            record_skipped(skipped, &source_file, project, SKIPPED_PARSER);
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

struct MutantJob {
    relative_source: PathBuf,
    source_path: String,
    mutant: Mutant,
}

/// The standing facts every unit of an analysis runs under,
/// the project and its governing file, the timeout, the
/// interpreter, budget deadline, extra pytest args, and progress.
struct UnitContext<'a> {
    project: &'a Path,
    governing_file: Option<&'a Path>,
    timeout: Duration,
    interpreter: &'a Path,
    progress: &'a Progress,
    budget_deadline: Option<Instant>,
    budget_exhausted: &'a AtomicBool,
    pytest_args: &'a [String],
}

impl<'a> UnitContext<'a> {
    fn budget_expired(&self) -> bool {
        if let Some(deadline) = self.budget_deadline {
            if Instant::now() >= deadline {
                self.budget_exhausted.store(true, Ordering::SeqCst);
                return true;
            }
        }
        false
    }
}

fn baseline_unit(context: &UnitContext, test_file: &Path, items: &[String]) -> Result<Baseline> {
    if interrupted_signal().is_some() {
        return Err(RunnerError::new("interrupted by signal"));
    }
    if context.budget_expired() {
        context.progress.baseline_done();
        return Ok(if items.is_empty() {
            Baseline::Whole(RunOutcome::BudgetExhausted)
        } else {
            Baseline::Items(vec![RunOutcome::BudgetExhausted; items.len()])
        });
    }
    let relative_test = test_file.strip_prefix(context.project).unwrap_or(test_file);
    let (_guard, copy) = copy_project(context.project, context.governing_file)?;
    let outcome = if items.is_empty() {
        run_pytest(
            context.interpreter,
            &copy,
            relative_test,
            context.timeout,
            None,
            context.pytest_args,
        )
        .map(Baseline::Whole)
    } else {
        let report = _guard.path.join("outcomes.xml");
        run_batched(
            context.interpreter,
            &copy,
            &report,
            relative_test,
            context.timeout,
            items,
            context.pytest_args,
        )
        .map(Baseline::Items)
    };
    context.progress.baseline_done();
    outcome
}

fn mutant_unit(
    context: &UnitContext,
    test_file: &Path,
    items: &[String],
    job: &MutantJob,
) -> Result<MutantRun> {
    if interrupted_signal().is_some() {
        return Err(RunnerError::new("interrupted by signal"));
    }
    if context.budget_expired() {
        context.progress.mutant_done();
        return Ok(if items.is_empty() {
            MutantRun::Whole(RunOutcome::BudgetExhausted)
        } else {
            MutantRun::Items(vec![RunOutcome::BudgetExhausted; items.len()])
        });
    }
    let relative_test = test_file.strip_prefix(context.project).unwrap_or(test_file);
    let (_guard, copy) = copy_project(context.project, context.governing_file)?;
    let outcome = (|| -> Result<MutantRun> {
        write_mutant(&copy.join(&job.relative_source), &job.mutant.source)?;
        if items.is_empty() {
            run_pytest(
                context.interpreter,
                &copy,
                relative_test,
                context.timeout,
                None,
                context.pytest_args,
            )
            .map(MutantRun::Whole)
        } else {
            let report = _guard.path.join("outcomes.xml");
            run_batched(
                context.interpreter,
                &copy,
                &report,
                relative_test,
                context.timeout,
                items,
                context.pytest_args,
            )
            .map(MutantRun::Items)
        }
    })();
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

fn resolve_changed_tests(project: &Path, base: &str) -> Result<(String, Vec<PathBuf>)> {
    let top_out = Command::new("git")
        .args(["-C"])
        .arg(project)
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .map_err(|_| RunnerError::new("git could not be executed for --changed"))?;
    if !top_out.status.success() {
        return Err(RunnerError::new(
            "the project is not inside a git repository",
        ));
    }
    let repo_root_raw = String::from_utf8_lossy(&top_out.stdout).trim().to_string();
    let repo_root =
        std::fs::canonicalize(&repo_root_raw).unwrap_or_else(|_| PathBuf::from(repo_root_raw));
    let commit_spec = format!("{base}^{{commit}}");
    let verify = Command::new("git")
        .args(["-C"])
        .arg(&repo_root)
        .args(["rev-parse", "--verify", &commit_spec])
        .output()
        .map_err(|_| RunnerError::new("git could not verify --changed base"))?;
    if !verify.status.success() {
        return Err(RunnerError::new(&format!("invalid git base ref - {base}")));
    }
    let verified_sha = String::from_utf8_lossy(&verify.stdout).trim().to_string();
    let merge_base_out = Command::new("git")
        .args(["-C"])
        .arg(&repo_root)
        .args(["merge-base", base, "HEAD"])
        .output()
        .ok();
    let compare_ref = match merge_base_out {
        Some(out) if out.status.success() => {
            String::from_utf8_lossy(&out.stdout).trim().to_string()
        }
        _ => verified_sha,
    };
    let diff_out = Command::new("git")
        .args(["-C"])
        .arg(&repo_root)
        .args([
            "diff",
            "--name-only",
            "-z",
            "--diff-filter=ACMR",
            &compare_ref,
        ])
        .output()
        .map_err(|_| RunnerError::new("git diff failed for --changed"))?;
    if !diff_out.status.success() {
        return Err(RunnerError::new(&format!(
            "git diff failed against - {base}"
        )));
    }
    let untracked_out = Command::new("git")
        .args(["-C"])
        .arg(&repo_root)
        .args(["ls-files", "--others", "--exclude-standard", "-z"])
        .output()
        .map_err(|_| RunnerError::new("git ls-files failed for --changed"))?;
    let mut paths = Vec::new();
    for buf in [&diff_out.stdout, &untracked_out.stdout] {
        for slice in buf.split(|&b| b == 0) {
            if slice.is_empty() {
                continue;
            }
            if let Ok(rel) = std::str::from_utf8(slice) {
                let abs = repo_root.join(rel);
                if let Ok(canon) = std::fs::canonicalize(&abs) {
                    if canon.starts_with(project) && !paths.contains(&canon) {
                        paths.push(canon);
                    }
                }
            }
        }
    }
    Ok((compare_ref, paths))
}

fn resolve_explicit_files(project: &Path, files: &[PathBuf]) -> Result<Vec<PathBuf>> {
    let cwd = std::env::current_dir().unwrap_or_else(|_| project.to_path_buf());
    let mut resolved = Vec::new();
    for file in files {
        let candidate = if file.is_absolute() {
            file.clone()
        } else if project.join(file).is_file() {
            project.join(file)
        } else {
            cwd.join(file)
        };
        let canon = std::fs::canonicalize(&candidate).map_err(|_| {
            RunnerError::new(&format!(
                "test file not found in project - {}",
                file.display()
            ))
        })?;
        if !canon.is_file() || !canon.starts_with(project) {
            return Err(RunnerError::new(&format!(
                "test file not found in project - {}",
                file.display()
            )));
        }
        if !resolved.contains(&canon) {
            resolved.push(canon);
        }
    }
    Ok(resolved)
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
    let options = AnalysisOptions {
        jobs,
        ..Default::default()
    };
    analyse_project_with_options(project, timeout_seconds, interpreter, &options)
}

/// Analyse one project directory with scoping, budget, concurrency, and pytest passthrough options.
pub fn analyse_project_with_options(
    project: &Path,
    timeout_seconds: f64,
    interpreter: &Path,
    options: &AnalysisOptions,
) -> Result<Analysis> {
    let project = std::fs::canonicalize(project)
        .map_err(|_| RunnerError::new("the project could not be read"))?;
    if !options.static_only {
        sweep_stale_scratch_dirs_in(&std::env::temp_dir(), Some(&project));
    }
    let jobs = options.jobs.max(1);
    let timeout = Duration::from_secs_f64(timeout_seconds.max(0.0));
    let budget_deadline = options
        .budget_seconds
        .map(|secs| Instant::now() + Duration::from_secs_f64(secs.max(0.0)));
    let budget_exhausted = AtomicBool::new(false);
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
    let (discovered_tests, mut sources) = discover(&project, &settings)?;
    let scoped = options.changed_base.is_some() || !options.test_files.is_empty();
    let mut scope_base_sha: Option<String> = None;
    let selected_tests: Vec<PathBuf> = if scoped {
        let mut allowed: Vec<PathBuf> = Vec::new();
        if let Some(base) = &options.changed_base {
            let (resolved_sha, changed) = resolve_changed_tests(&project, base)?;
            scope_base_sha = Some(resolved_sha);
            for test in &discovered_tests {
                if changed.contains(test) && !allowed.contains(test) {
                    allowed.push(test.clone());
                }
            }
        }
        if !options.test_files.is_empty() {
            let explicit = resolve_explicit_files(&project, &options.test_files)?;
            for path in explicit {
                sources.retain(|s| s != &path);
                if !allowed.contains(&path) {
                    allowed.push(path);
                }
            }
        }
        allowed.sort();
        allowed
    } else {
        discovered_tests
    };

    let scope_files: Vec<String> = if scoped {
        selected_tests
            .iter()
            .map(|p| relative_posix(p, &project))
            .collect()
    } else {
        Vec::new()
    };

    let mut static_findings = Vec::new();
    let mut test_files: Vec<PathBuf> = Vec::new();
    let mut prepared: Vec<(String, Vec<String>, Vec<String>)> = Vec::new();
    let mut skipped_record: Vec<(PathBuf, SkippedFile)> = Vec::new();
    if options.static_only {
        let conftest_cache: Mutex<
            std::collections::HashMap<PathBuf, std::result::Result<String, &'static str>>,
        > = Mutex::new(std::collections::HashMap::new());
        let scan_results = run_units(jobs, selected_tests.len(), |index| {
            if interrupted_signal().is_some() {
                return (Vec::new(), Vec::new());
            }
            if let Some(deadline) = budget_deadline {
                if Instant::now() >= deadline {
                    budget_exhausted.store(true, Ordering::SeqCst);
                    return (Vec::new(), Vec::new());
                }
            }
            let test_file = &selected_tests[index];
            let mut local_skipped: Vec<(PathBuf, SkippedFile)> = Vec::new();
            let source_text = match read_text_classified(test_file) {
                Ok(text) => text,
                Err(reason) => {
                    record_skipped(&mut local_skipped, test_file, &project, reason);
                    return (Vec::new(), local_skipped);
                }
            };
            if selectable_test_items(&source_text, Some(&settings)).is_err() {
                record_skipped(&mut local_skipped, test_file, &project, SKIPPED_PARSER);
                return (Vec::new(), local_skipped);
            }
            let display = relative_posix(test_file, &project);
            let floor = chain_floor(&project, test_file);
            let mut folders: Vec<PathBuf> = Vec::new();
            let mut folder = test_file
                .parent()
                .map(|parent| parent.to_path_buf())
                .unwrap_or_else(|| project.clone());
            while folder != floor {
                folders.push(folder.clone());
                match folder.parent() {
                    Some(parent) => folder = parent.to_path_buf(),
                    None => break,
                }
            }
            folders.push(floor);
            let mut chain: Vec<String> = Vec::new();
            for folder in folders.iter().rev() {
                let candidate = folder.join("conftest.py");
                if candidate.is_file() {
                    let cached = {
                        conftest_cache
                            .lock()
                            .expect("the conftest cache stands")
                            .get(&candidate)
                            .cloned()
                    };
                    let outcome = match cached {
                        Some(entry) => entry,
                        None => {
                            let computed = match read_text_classified(&candidate) {
                                Ok(source) => {
                                    if crate::pyscan::scan_source(
                                        "",
                                        "conftest.py",
                                        None,
                                        Some(std::slice::from_ref(&source)),
                                    )
                                    .is_ok()
                                    {
                                        Ok(source)
                                    } else {
                                        Err(SKIPPED_SCANNER)
                                    }
                                }
                                Err(reason) => Err(reason),
                            };
                            conftest_cache
                                .lock()
                                .expect("the conftest cache stands")
                                .insert(candidate.clone(), computed.clone());
                            computed
                        }
                    };
                    match outcome {
                        Ok(source) => chain.push(source),
                        Err(reason) => {
                            record_skipped(&mut local_skipped, &candidate, &project, reason)
                        }
                    }
                }
            }
            let translated = source_text.replace("\r\n", "\n").replace('\r', "\n");
            let findings = match crate::pyscan::scan_source(
                &translated,
                &display,
                Some(&settings),
                Some(&chain),
            ) {
                Ok(items) => items,
                Err(_) => {
                    record_skipped(&mut local_skipped, test_file, &project, SKIPPED_SCANNER);
                    return (Vec::new(), local_skipped);
                }
            };
            (findings, local_skipped)
        });
        for (findings, local_skipped) in scan_results {
            static_findings.extend(findings);
            for (native, entry) in local_skipped {
                if !skipped_record
                    .iter()
                    .any(|(_, existing)| existing.path == entry.path)
                {
                    skipped_record.push((native, entry));
                }
            }
        }
        skipped_record.sort_by(|a, b| a.0.cmp(&b.0));
        let skipped_files: Vec<SkippedFile> =
            skipped_record.into_iter().map(|(_, entry)| entry).collect();
        return Ok(Analysis {
            project: project
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default(),
            static_findings,
            verdicts: Vec::new(),
            collection_settings: settings.non_defaults(),
            settings_source,
            budget_seconds: options.budget_seconds,
            budget_exhausted: budget_exhausted.load(Ordering::SeqCst),
            scope_base: options.changed_base.clone(),
            scope_base_sha,
            scope_files,
            skipped_files,
        });
    }
    for test_file in &selected_tests {
        let source_text = match read_text_classified(test_file) {
            Ok(text) => text,
            Err(reason) => {
                record_skipped(&mut skipped_record, test_file, &project, reason);
                continue;
            }
        };
        let Ok(items) = selectable_test_items(&source_text, Some(&settings)) else {
            record_skipped(&mut skipped_record, test_file, &project, SKIPPED_PARSER);
            continue;
        };
        let display = relative_posix(test_file, &project);
        let chain = conftest_chain(&project, test_file, &mut skipped_record)?;
        let Ok(findings) = scan_file(test_file, &display, Some(&settings), Some(&chain)) else {
            record_skipped(&mut skipped_record, test_file, &project, SKIPPED_SCANNER);
            continue;
        };
        static_findings.extend(findings);
        test_files.push(test_file.clone());
        prepared.push((source_text, items, chain));
    }

    let progress = Progress::new(test_files.len());
    let context = UnitContext {
        project: &project,
        governing_file: governing_file.as_deref(),
        timeout,
        interpreter,
        progress: &progress,
        budget_deadline,
        budget_exhausted: &budget_exhausted,
        pytest_args: &options.pytest_args,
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
            let scoped_imports = if scoped {
                Some((prepared[index].0.as_str(), prepared[index].2.as_slice()))
            } else {
                None
            };
            file_mutants(
                &test_files[index],
                &sources,
                &project,
                scoped_imports,
                &mut skipped_record,
            )?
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
        let (source_text, items, _) = &prepared[index];
        let baseline = std::mem::replace(&mut baselines[index], Baseline::Whole(RunOutcome::Empty));
        match baseline {
            Baseline::Whole(whole) => {
                let (baseline_ok, baseline_timed_out, no_tests) = match whole {
                    RunOutcome::Empty => (false, false, true),
                    RunOutcome::Passed => (true, false, false),
                    RunOutcome::Timeout | RunOutcome::BudgetExhausted => (false, true, false),
                    RunOutcome::Failed => (false, false, false),
                };
                let mut file_budget_hit = whole == RunOutcome::BudgetExhausted;
                let mut outcomes: Vec<MutantOutcome> = Vec::new();
                if whole == RunOutcome::Passed {
                    for (mutant_index, job) in mutants_per_file[index].iter().enumerate() {
                        let slot = unit_of[index][mutant_index].expect("the unit stands");
                        let run = unit_runs[slot].take().expect("the unit ran");
                        if let MutantRun::Whole(outcome) = run {
                            if outcome == RunOutcome::BudgetExhausted {
                                file_budget_hit = true;
                            }
                            outcomes.push(MutantOutcome {
                                source_path: job.source_path.clone(),
                                mutant: job.mutant.clone(),
                                killed: outcome == RunOutcome::Failed,
                                timed_out: matches!(
                                    outcome,
                                    RunOutcome::Timeout | RunOutcome::BudgetExhausted
                                ),
                            });
                        }
                    }
                }
                let mut verdict = FileVerdict {
                    path: relative_posix(relative_test, Path::new("")),
                    test_functions: Vec::new(),
                    baseline_ok,
                    outcomes,
                    functions: Vec::new(),
                    whole_file: true,
                    no_tests,
                    partial_selection: false,
                    baseline_timed_out,
                    inconclusive_reason: None,
                };
                if file_budget_hit && verdict.status() == "inconclusive" {
                    verdict.inconclusive_reason = Some("budget_exhausted".to_string());
                }
                verdicts.push(verdict);
            }
            Baseline::Items(base_outcomes) => {
                let mut file_budget_hit = base_outcomes.contains(&RunOutcome::BudgetExhausted);
                let mut function_verdicts: Vec<FunctionVerdict> = items
                    .iter()
                    .zip(base_outcomes.iter())
                    .map(|(name, outcome)| FunctionVerdict {
                        name: name.clone(),
                        baseline_ok: *outcome == RunOutcome::Passed,
                        outcomes: Vec::new(),
                        baseline_timed_out: matches!(
                            *outcome,
                            RunOutcome::Timeout | RunOutcome::BudgetExhausted
                        ),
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
                            if outcome == RunOutcome::BudgetExhausted {
                                file_budget_hit = true;
                            }
                            function.outcomes.push(MutantOutcome {
                                source_path: job.source_path.clone(),
                                mutant: job.mutant.clone(),
                                killed: outcome == RunOutcome::Failed,
                                timed_out: matches!(
                                    outcome,
                                    RunOutcome::Timeout | RunOutcome::BudgetExhausted
                                ),
                            });
                        }
                    }
                }
                let baseline_ok = function_verdicts.iter().any(|item| item.baseline_ok);
                let outcomes = aggregate_outcomes(&function_verdicts);
                let partial_selection =
                    has_unselected_test_shapes(source_text, items, Some(&settings))
                        .map_err(|refusal| RunnerError::new(&refusal.message))?;
                let mut verdict = FileVerdict {
                    path: relative_posix(relative_test, Path::new("")),
                    test_functions: items.clone(),
                    baseline_ok,
                    outcomes,
                    functions: function_verdicts,
                    whole_file: false,
                    no_tests: false,
                    partial_selection,
                    baseline_timed_out: false,
                    inconclusive_reason: None,
                };
                if file_budget_hit && verdict.status() == "inconclusive" {
                    verdict.inconclusive_reason = Some("budget_exhausted".to_string());
                }
                verdicts.push(verdict);
            }
        }
    }

    skipped_record.sort_by(|a, b| a.0.cmp(&b.0));
    let skipped_files: Vec<SkippedFile> =
        skipped_record.into_iter().map(|(_, entry)| entry).collect();
    Ok(Analysis {
        project: project
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default(),
        static_findings,
        verdicts,
        collection_settings: settings.non_defaults(),
        settings_source,
        budget_seconds: options.budget_seconds,
        budget_exhausted: budget_exhausted.load(Ordering::SeqCst),
        scope_base: options.changed_base.clone(),
        scope_base_sha,
        scope_files,
        skipped_files,
    })
}

#[cfg(all(test, unix))]
mod sweep_tests {
    use super::sweep_stale_scratch_dirs_in;
    use std::process::Command;

    #[test]
    fn test_sweep_skips_ancestor_of_protected_project_and_cleans_siblings() {
        let root =
            std::env::temp_dir().join(format!("ostensible-sweep-unit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();

        let mut short_child = Command::new("sh").args(["-c", "exit 0"]).spawn().unwrap();
        let dead_pid = short_child.id();
        let _ = short_child.wait();

        let ancestor_stale = root.join(format!("ostensible-{dead_pid}-1"));
        let nested_proj = ancestor_stale.join("nested_proj");
        let sibling_stale = root.join(format!("ostensible-{dead_pid}-2"));
        std::fs::create_dir_all(&nested_proj).unwrap();
        std::fs::create_dir_all(&sibling_stale).unwrap();

        let canon_proj = std::fs::canonicalize(&nested_proj).unwrap();
        sweep_stale_scratch_dirs_in(&root, Some(&canon_proj));

        assert!(
            ancestor_stale.exists(),
            "sweep must preserve stale scratch directory that is an ancestor of the protected project"
        );
        assert!(
            !sibling_stale.exists(),
            "sweep must still remove unrelated sibling dead-PID scratch directories"
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
