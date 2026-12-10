# Ostensible Operator Guide

Ostensible asks whether a test can fail. It combines a static tautology scan (`mock_return_value`, `self_comparison`, and `constant_assert`) with a fast four-family dynamic mutation panel over Python `pytest` suites, reporting both static findings and test items that stay green across every applicable source mutant.

## Installation

### Building from Source

With a Rust 1.80 or newer toolchain installed, build and install directly from the repository.

```sh
cargo install --git https://github.com/david-engelmann/ostensible --locked
```

### Prebuilt Release Archive

For releases cut from `v0.20.0` onward on Linux (`x86_64`, `aarch64`) and macOS (`aarch64`, `x86_64`), the installer downloads the matching GitHub Release archive, verifies its SHA-256 digest, and atomically installs `ostensible` into `$HOME/.local/bin` (or `$OSTENSIBLE_INSTALL_DIR`).

```sh
curl -fsSL https://raw.githubusercontent.com/david-engelmann/ostensible/main/install.sh | sh
```

Pin a specific release tag that carries release archives by passing `--version v0.26.1` or setting `OSTENSIBLE_VERSION=v0.26.1`. Because `install.sh` does not edit shell profile files, ensure `$HOME/.local/bin` (or your custom `--bin-dir` / `$OSTENSIBLE_INSTALL_DIR`) stands on `PATH` in your shell (`export PATH="$HOME/.local/bin:$PATH"`). On Windows (`x86_64-pc-windows-msvc`), run `install.ps1` or download the `.zip` archive and its `.sha256` file from the GitHub Releases page.

## Preparing Your Python Environment

Ostensible runs `<interpreter> -m pytest -q -p no:cacheprovider` inside temporary scratch copies of the target project. When `--python PATH` is supplied, that interpreter is used directly without falling through. Otherwise, the environment-derived candidates below are checked in order, and a candidate whose interpreter file does not exist falls through to the next.

1. The path given by `--python PATH`, used directly without fallback.
2. The project's own virtual environment, `<project>/.venv/bin/python3` (`<project>\.venv\Scripts\python.exe` on Windows).
3. The active virtual environment named by a non-empty `VIRTUAL_ENV`, at `bin/python3` under it (`Scripts\python.exe` on Windows).
4. `python3` on `PATH`.

Before any analysis, ostensible runs the chosen interpreter once with `-c "import pytest"`. If that run cannot start or exits non-zero, it prints `pytest is not available to the chosen interpreter - <interpreter>` to standard error and exits `2` without analysing anything.

```sh
ostensible --python /path/to/project/.venv/bin/python3 /path/to/project
```

Make sure `pytest` imports the code under test from each temporary scratch copy rather than from an editable install (`pip install -e .`) pointing back at your original checkout directory, or every mutant in the scratch copy will go unexecuted and appear to survive. Install third-party test dependencies without editable-installing the target package itself, and for `src/`-layout repositories configure `pythonpath = ["src"]` inside `pyproject.toml` (or `pythonpath = src` inside `pytest.ini`), which `pytest 9.1.1` resolves relative to each scratch copy's `rootdir`, unlike an absolute `PYTHONPATH`.

On Windows, a project `.venv` or an active `VIRTUAL_ENV` is found through `Scripts\python.exe`, so no `python3.exe` alias is needed. Only the last fallback runs `python3` from `PATH`, which on a machine without Python can reach the Microsoft Store `python3.exe` stub, so pass `--python` when no virtual environment is present.

Both test discovery and scratch copying skip `.venv`, `venv`, `env`, `.tox`, `.nox`, `.mypy_cache`, `.ruff_cache`, `node_modules`, `build`, `dist`, and `site-packages`. Scratch copies additionally skip `__pycache__`, `.git`, `.pytest_cache`, and `.pyc` files while preserving other dot-prefixed configuration directories, whereas test and source discovery skips dot-prefixed subdirectories inside `<project>` while allowing `<project>` itself to live anywhere on disk. Individual `.py` files inside `<project>` whose bytes are not valid UTF-8 or whose syntax does not parse are skipped during project analysis rather than aborting sibling test files.

## Command Line Interface

```
usage: ostensible [--json] [--timeout SECONDS] [--budget SECONDS] [--python PATH] [--changed BASE] [--file PATH] [--pytest-arg ARG] [--check] [--version] [--jobs N] [--completions SHELL] <project>
```

Options

- `-h`, `--help` Print the help summary to standard output and exit `0`.
- `--json` Print the `ostensible-report/3` JSON document to standard output instead of the human-readable text report.
- `--timeout SECONDS` Strict per-invocation timeout in seconds for each baseline or mutant `pytest` file run (default `30`). Accepts integer or floating-point values and terminates the full child process group on expiry.
- `--budget SECONDS` Total wall-clock budget in seconds across the run. Unjudged files and functions read `inconclusive` once exhausted.
- `--python PATH` The interpreter that runs every `pytest` run. Without it the interpreter is resolved as described in the previous section.
- `--changed BASE` Judge only test files added, modified, or untracked relative to git ref `BASE`, mutating only their statically imported source modules.
- `--file PATH` Judge only the named test file and its statically imported source modules (repeatable).
- `--pytest-arg ARG` Forward an extra argument to every `pytest` invocation (repeatable).
- `--check` Print the report unchanged, then exit `1` if it carries at least one static finding or at least one test file verdict of `decorative_candidate`, and `0` if it carries neither.
- `-V`, `--version` Print `ostensible` and the version on one line and exit `0`.
- `--jobs N` Run independent baseline and mutant `pytest` invocations across `N` worker threads (default `1`).
- `--completions SHELL` Print a shell completion script for `bash`, `zsh`, `fish`, or `powershell` to standard output and exit `0`.
- `<project>` Path to the Python project directory to analyse.

Exit codes

- `0` Analysis completed (or `--help`, `--version`, or `--completions` printed). Without `--check`, inspect `static_findings` and `verdicts` in the output to enforce policy in CI.
- `1` Under `--check` only, the report carries a static finding or a `decorative_candidate` file verdict.
- `2` Usage error (the error line names the offending argument), missing project directory, invalid `--changed` ref or `--file` path, an interpreter that cannot import `pytest`, or unreadable directory walk.
- `128 + signal` Interrupted by `SIGINT` (`130`) or `SIGTERM` (`143`) after killing active child process groups and removing scratch directories.

## How Ostensible Evaluates a Suite

### 1. Collection Settings Discovery

Before scanning or running tests, Ostensible walks upward from `<project>` to the filesystem root to locate the governing `pytest` configuration source across all seven `pytest 9.1.1` sources in precedence order (`pytest.toml`, `.pytest.toml`, `pytest.ini`, `.pytest.ini`, `pyproject.toml` carrying `[tool.pytest]` or `[tool.pytest.ini_options]`, `tox.ini`, and `setup.cfg`). Custom `python_files` patterns govern test file discovery, `python_functions` and `python_classes` prefix-or-glob patterns govern dynamic test item selection, and `python_functions` governs which functions and methods inside discovered test files are inspected by the static scan (`python_classes` does not filter static scanning). When non-default settings are active, the report records them alongside their source location (`"project root"` or a relative parent walk such as `".."`).

### 2. Static Tautology Scan

Ostensible parses every discovered test file and its `conftest.py` chain without executing untrusted code and reports three static finding kinds inside functions and methods matching `python_functions` (excluding fixture-decorated definitions)

- `mock_return_value` Direct `.return_value` assignment in a test body where a call on the configured object (or a local variable assigned from that call) is asserted equal to the configured expression, plus literal `.return_value` configurations returned or yielded from helper functions in the same module and module-level or `conftest.py` fixtures along the directory chain (respecting shadowing and overrides, `yield` setup statements prior to the first `yield`, `yield from` delegating fixtures, and top-level `if`, `try`, `for`, `while`, `with`, and `match` blocks in source order).
- `self_comparison` Comparing an expression directly against itself in an assertion (such as `assert x == x`).
- `constant_assert` Asserting the literal constant expected by the assertion (`assert True`, or `unittest`-style `self.assertTrue(True)`, `self.assertFalse(False)`, and `self.assertIsNone(None)`).

### 3. Dynamic Mutation Panel

For each discovered test file, Ostensible pairs matching source modules (`test_foo.py` or `foo_test.py` pairs with `foo.py`, falling back to all discovered project source modules when no stem match exists) and generates mutants across four deterministic operators

- `return_none` Replaces a non-`None` `return <expr>` value with `return None`.
- `compare_invert` Inverts the first comparison operator of a comparison (`==` to `!=`, `<` to `>=`, `>` to `<=`, `in` to `not in`, `is` to `is not`, and their converses).
- `bool_negate` Flips `True` to `False` and `False` to `True`.
- `constant_shift` Produces two mutants per integer or floating-point numeric constant site, shifting the constant by `+1` and `-1`.

Selectable test functions and `ClassName::method_name` items run unmutated first in a shared baseline scratch copy for that test file. Passing items then run against each mutant (one scratch copy per mutant shared across the passing items of that file), recording each mutant's `"result"` in JSON as `"killed"` (test turned red), `"survived"` (test stayed green), or `"timeout"` (run hit `--timeout`).

## Worked Example of a Decorative Test an Agent Wrote

`examples/demo_project` carries two test files. `test_calc.py` asserts real behavior of `calc.py`. `test_greeter.py` holds the kind of test a coding agent writes to make a suite look covered.

```python
def test_fetch_returns_what_it_was_told():
    client = Mock()
    client.fetch.return_value = 42
    result = client.fetch()
    assert result == 42
```

The test configures a mock to return 42, calls the mock, and asserts it returned 42. No code under test runs, so nothing the project ships can turn it red. Run the tool on the folder.

```
ostensible examples/demo_project
```

Two readings in the report name this test. The static scan prints `test_greeter.py line 8 - mock_return_value`, because the assertion checks a value read from a mock against the value the mock was assigned. The mutation panel prints `test_greeter.py - decorative_candidate`, because the one mutant that applied to `greeter.py` (`return_none` at line 2) left the test green. In the same run every function in `test_calc.py` reads `can_fail`, and the file turned red under 9 of 9 mutants. The full report is in `examples/demo_report.txt`.

Under `--check` the same run exits at 1, because the report carries a static finding and a decorative candidate. A project whose report carries neither exits at 0, so the flag works as a pull request gate. Both verdicts are candidates for review, not proof, and the fixed panel is the only evidence behind them.

## Three Decorative Shapes an Agent Can Write

The fixture `examples/agent_written` holds one source module and one test file. Every test either asserts a mock against its own configured value, compares a value to itself, or asserts a constant. Two of the tests still call `label()`.

```python
from unittest.mock import Mock

from widget import label


def test_fetch_returns_what_it_was_told():
    client = Mock()
    client.fetch.return_value = 42
    result = client.fetch()
    assert result == 42


def test_value_equals_itself():
    value = label()
    assert value == value


def test_constant_passes():
    label()
    assert True
```

```
ostensible examples/agent_written
```

The captured report below is the verbatim output of that command, also stored as `examples/agent_written_report.txt`.

```
ostensible report
project - agent_written
schema - ostensible-report/3

static findings
test_widget.py line 10 - mock_return_value - assertion checks a value read from a mock against the return value the mock was assigned, 42
test_widget.py line 15 - self_comparison - assertion compares value with itself
test_widget.py line 20 - constant_assert - assertion on the constant true value

test file verdicts
test_widget.py - decorative_candidate
  function - test_fetch_returns_what_it_was_told - decorative_candidate
    decorative candidate - this function stayed green under every applicable mutant in the fixed panel
    mutant that walked through - widget.py - return_none at line 2 - return value 'ok'
  function - test_value_equals_itself - decorative_candidate
    decorative candidate - this function stayed green under every applicable mutant in the fixed panel
    mutant that walked through - widget.py - return_none at line 2 - return value 'ok'
  function - test_constant_passes - decorative_candidate
    decorative candidate - this function stayed green under every applicable mutant in the fixed panel
    mutant that walked through - widget.py - return_none at line 2 - return value 'ok'
  decorative candidate - every judged function in this file stayed green under every applicable mutant in the fixed panel

A surviving mutant is evidence about this fixed panel only. It does not prove a test is worthless and a killed mutant does not prove a test is strong.
```

The static scan names all three tautology shapes. The mutation panel reads the file and every function as `decorative_candidate`, because the one mutant that applied (`return_none` at `widget.py` line 2) left every test green. `--check` exits at 1 on this fixture, and its printed report is byte-identical to the text report. Without `--check` the process exits at 0, even though the report names decorative tests. The same run under `--json` is stored as `examples/agent_written_report.json`.

For a mixed project, `examples/demo_project` still shows `test_calc.py` reading `can_fail` next to a decorative mock test. Both fixtures are listed in `examples/README.md`.

## Reading Verdicts and Rollups

Each function or method receives one of five status values

- `inconclusive` Either the unmutated baseline run timed out, or the baseline passed, zero mutants were killed, and at least one mutant timed out.
- `baseline_failed` The unmutated baseline run failed without timing out, so the item is not judged decorative.
- `no_applicable_mutants` The baseline passed and zero mutants in the four-operator panel applied to the paired source files.
- `decorative_candidate` The baseline passed, at least one mutant applied, and **every** applicable mutant survived without timing out. Every surviving mutant is listed beneath the function.
- `can_fail` The baseline passed and at least one mutant turned the test red.

File-level verdicts roll up their member function verdicts in the exact order evaluated by the runner

- `decorative_candidate` Zero functions have `baseline_failed`, at least one function is judged (`baseline_ok` with at least one applicable mutant), and every judged function has status `decorative_candidate`.
- `can_fail` Otherwise, at least one function in the file has status `can_fail`.
- `baseline_failed` Zero functions are `can_fail` and **at least one** function has status `baseline_failed` (preventing a broken sibling test from allowing a file to be labelled `decorative_candidate`).
- `inconclusive` Neither `decorative_candidate`, `can_fail`, nor `baseline_failed` fired, and at least one function has status `inconclusive` (such as a mutant timeout or a baseline timeout without judged `decorative_candidate` siblings).
- `no_applicable_mutants` Every function in the file had `no_applicable_mutants`. When static item selection finds zero selectable functions or methods in a file (`whole_file` fallback), Ostensible executes the whole file (`can_fail`, `decorative_candidate`, `baseline_failed`, or `inconclusive`) and reports `no_applicable_mutants` when `pytest` collects zero tests (`no_tests`) or zero mutants apply.

## Report Schema (`ostensible-report/3`)

Under `--json`, Ostensible prints a sorted-key JSON object carrying `"schema"` set to `"ostensible-report/3"`. Top-level keys include

- `project` Project folder name.
- `schema` Always `"ostensible-report/3"`.
- `collection_settings` and `collection_settings_source` Present when non-default `pytest` naming patterns govern the run.
- `static_findings` List of `{ "path", "line", "kind", "detail" }` objects.
- `verdicts` List of per-test-file objects containing `path`, `status`, `whole_file`, `no_tests`, `partial_selection`, `test_functions`, `functions` (per-item `name`, `status`, `mutants`, `surviving_mutants` where each mutant entry carries `"result"` as `"killed"`, `"survived"`, or `"timeout"`), `mutants`, and `surviving_mutants`.

## GitHub Actions Pull Request Check

The workflow below builds `ostensible`, installs third-party test dependencies into `.venv` without an editable `.pth` back to the checkout (for `src/` layouts, set `pythonpath = ["src"]` in `pyproject.toml` or `pythonpath = src` in `pytest.ini`), writes the `ostensible-report/3` JSON report, and fails the job if any static finding, whole-file `decorative_candidate`, or individual `decorative_candidate` function inside a mixed test file is detected.

```yaml
name: decorative-tests

on:
  pull_request:

permissions:
  contents: read

jobs:
  ostensible:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-python@v5
        with:
          python-version: "3.12"
      - name: Install third-party test dependencies
        run: |
          python3 -m venv .venv
          .venv/bin/pip install pytest -r requirements-dev.txt
      - name: Build ostensible
        run: cargo install --git https://github.com/david-engelmann/ostensible --locked
      - name: Audit suite for decorative tests
        run: |
          PATH="$PWD/.venv/bin:$PATH" ostensible --json "$PWD" > ostensible-report.json
          python3 - <<'PY'
          import json, pathlib, sys
          report = json.loads(pathlib.Path("ostensible-report.json").read_text())
          findings = report.get("static_findings", [])
          decorative_files = [
              v["path"] for v in report.get("verdicts", [])
              if v.get("status") == "decorative_candidate"
          ]
          decorative_funcs = [
              f"{v['path']}::{fn['name']}"
              for v in report.get("verdicts", [])
              for fn in v.get("functions", [])
              if fn.get("status") == "decorative_candidate"
          ]
          if findings or decorative_files or decorative_funcs:
              print("Static findings", len(findings))
              print("Decorative files", decorative_files)
              print("Decorative functions", decorative_funcs)
              sys.exit(1)
          PY
```

The Python step also fails on a `decorative_candidate` function inside a mixed test file. To gate only on static findings and whole-file `decorative_candidate` verdicts, replace both commands in that step with `ostensible --check "$PWD"`, which exits `1` on either. Because `.venv` sits in the project root, ostensible resolves `.venv/bin/python3` on its own, so the `PATH` prefix is optional.
