# Ostensible Architecture

Ostensible asks whether a Python `pytest` test can fail for a real reason. Its implementation is a zero-dependency pure-Rust crate (`src/`) organised into five deterministic stages so static analysis never executes untrusted code and dynamic mutation applies edits inside temporary scratch copies rather than modifying `<project>` in place.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/ostensible/main/docs/media/how-it-works-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/ostensible/main/docs/media/how-it-works-light.svg" alt="How ostensible works" width="900">
  </picture>
</p>

## Pipeline Stages

### 1. Upward Collection Settings Resolver (`src/settings.rs`)

Before touching any test file, Ostensible walks upward from `<project>` to the filesystem root to find the single governing configuration source `pytest 9.1.1` would select. Within each directory, it checks the seven `pytest 9.1.1` sources in strict precedence order (`pytest.toml`, `.pytest.toml`, `pytest.ini`, `.pytest.ini`, `pyproject.toml` carrying `[tool.pytest]` or `[tool.pytest.ini_options]`, `tox.ini`, and `setup.cfg`) using its own pure-Rust TOML and INI readers. Custom `python_files` globs govern file discovery, `python_functions` and `python_classes` govern dynamic item selection, and `python_functions` governs static tautology scanning.

### 2. Pure-Rust Python 3.12 Lexer, Parser, and Static Scanner (`src/pyscan.rs`)

Ostensible embeds a complete pure-Rust Python 3.12 lexer, indentation/nesting-bounded parser, Unicode NFKC identifier normalizer, and `ast.unparse`-compatible expression renderer. Without importing or executing target Python modules, it resolves `conftest.py` chains from root to leaf (tracking shadowing, `yield` setup prefixes, `yield from` intra-module fixture delegation, fixture-decorated class poisoning, and top-level `if`, `try`, `for`, `while`, `with`, and `match` blocks in source order) to convict three tautology classes

- `mock_return_value` Asserting a call on a mock (or a local variable assigned from that call) against the exact value assigned to `.return_value` directly or through module helpers and `conftest.py` fixtures.
- `self_comparison` Comparing an expression directly to itself (`assert x == x`).
- `constant_assert` Asserting the literal constant expected by the assertion (`assert True`, `self.assertTrue(True)`, `self.assertFalse(False)`, `self.assertIsNone(None)`).

### 3. Four-Operator AST Mutator (`src/mutations.rs`)

For each discovered test file (or each scoped test file under `--changed` or `--file`), Ostensible pairs statically imported local source modules (falling back to stem-matching modules or, when neither matches, all discovered project sources so dynamic imports never judge silently against an empty set) and emits deterministic source mutants across four fast operators (`return_none`, `compare_invert`, `bool_negate`, and `constant_shift` by `+1` and `-1` on integer and floating-point constants). Pure-memory `inspect_source_str` (`src/inspect.rs`) runs stages 1 through 3 inline with zero threads or filesystem calls on `wasm32-unknown-unknown`.

### 4. Scratch-Copy Baseline and Mutant Runner (`src/runner.rs`)

Ostensible itself never modifies `<project>` in place. On Unix startups, `sweep_stale_scratch_dirs` removes any leftover dead-PID `ostensible-<pid>-<seq>` temp directories before copying the project (and any parent governing config file) into RAII-guarded `ScratchGuard` folders. It runs passing baseline items first (`<interpreter> -m pytest -q -p no:cacheprovider`, forwarding any `--pytest-arg` flags, with the interpreter from `--python` or resolved from the project `.venv`, `VIRTUAL_ENV`, then `python3`), and evaluates each mutant inside a fresh scratch copy under the strict per-file `--timeout` deadline and optional `--budget`. Unix runs place every `pytest` child in an isolated process group (`process_group(0)`), bind `PR_SET_PDEATHSIG` (`SIGKILL`) on Linux children, bind `stdin` to null, kill the full process group on timeout, and register zero-dependency `SIGINT`/`SIGTERM` handlers so child groups and scratch directories clean up cleanly on interruption. Windows uses best-effort `Child::kill()` plus RAII `ScratchGuard` cleanup on normal exit and drop.

### 5. Verdict Rollup and Deterministic Renderer (`src/model.rs`, `src/report.rs`)

Function verdicts (`can_fail`, `decorative_candidate`, `inconclusive`, `baseline_failed`, `no_applicable_mutants`) roll up to file-level verdicts under `FileVerdict::status()`, rendering byte-identically as human-readable text or sorted-key `ostensible-report/3` JSON.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/ostensible/main/docs/media/gate-truth-arc-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/ostensible/main/docs/media/gate-truth-arc-light.svg" alt="Gate Truth suite boundary" width="900">
  </picture>
</p>
