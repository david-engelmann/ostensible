<p align="center">
  <a href="https://github.com/david-engelmann/ostensible">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/ostensible/main/docs/media/ostensible-lockup-dark.svg">
      <img src="https://raw.githubusercontent.com/david-engelmann/ostensible/main/docs/media/ostensible-lockup-light.svg" alt="ostensible" height="56">
    </picture>
  </a>
</p>

<h3 align="center">Mutate code under test and scan mock tautologies to convict tests that cannot fail.</h3>

<p align="center">AI coding agents routinely ship green tests that assert a mock returns what the mock was configured to return, or execute code without asserting anything falsifiable. <code>ostensible</code> combines a pure-Rust static tautology scanner with a fast four-family <code>pytest</code> mutation panel so decorative tests are named on the pull request alongside the exact mutants that walked through them.</p>

<p align="center">
  <a href="https://github.com/david-engelmann/ostensible/blob/main/docs/STUDY.md"><b>500-Package Study</b></a> |
  <a href="https://github.com/david-engelmann/ostensible/blob/main/docs/GUIDE.md">Operator Guide</a> |
  <a href="https://david-engelmann.github.io/ostensible/playground/"><b>Live WASM Lab</b></a> |
  <a href="https://github.com/david-engelmann/ostensible/blob/main/docs/CI.md">GitHub Action</a> |
  <a href="https://david-engelmann.github.io/ostensible/">Handbook</a> |
  <a href="https://github.com/david-engelmann/ostensible/blob/main/docs/EXAMPLES.md">Examples</a> |
  <a href="https://github.com/david-engelmann/ostensible/blob/main/docs/ARCHITECTURE.md">Architecture</a> |
  <a href="https://github.com/david-engelmann/ostensible/blob/main/docs/FORMATS.md">Wire Formats</a> |
  <a href="https://github.com/david-engelmann/ostensible/releases/tag/v0.30.0">Releases</a>
</p>

<p align="center">
  <a href="https://github.com/david-engelmann/ostensible/actions/workflows/ci.yml"><img src="https://github.com/david-engelmann/ostensible/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://david-engelmann.github.io/ostensible/"><img src="https://img.shields.io/badge/handbook-17%20chapters-e11d48" alt="Published handbook"></a>
  <a href="https://david-engelmann.github.io/ostensible/playground/"><img src="https://img.shields.io/badge/playground-WASM-f43f5e" alt="WASM Playground"></a>
  <a href="https://crates.io/crates/ostensible"><img src="https://img.shields.io/crates/v/ostensible.svg" alt="crates.io"></a>
  <a href="https://docs.rs/ostensible"><img src="https://img.shields.io/docsrs/ostensible" alt="docs.rs"></a>
  <a href="https://github.com/david-engelmann/ostensible/releases/tag/v0.30.0"><img src="https://img.shields.io/badge/release-v0.30.0-be123c" alt="Release v0.30.0"></a>
  <a href="https://github.com/david-engelmann/ostensible/blob/main/Cargo.toml"><img src="https://img.shields.io/badge/MSRV-1.80-informational" alt="MSRV 1.80"></a>
  <a href="https://github.com/david-engelmann/ostensible/blob/main/LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT License"></a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/ostensible/main/docs/media/hero-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/ostensible/main/docs/media/hero-light.svg" alt="ostensible static tautology scan and four-family mutation panel overview" width="900">
  </picture>
</p>

<p align="center">
  <b>500 popular PyPI packages audited with zero Python executed.</b> Across <code>21,303</code> test files and <code>433,493</code> test functions (<code>143.5 s</code>, <code>99.88%</code> CPython 3.12 parse parity), <code>ostensible</code> flagged <code>190</code> non-reflexivity unfalsifiable assertions across <code>43</code> packages (<code>49</code> direct mock, literal, or tuple bugs across <code>21</code> packages) plus <code>800</code> self-comparisons. On <code>23</code> pure-Python packages run dynamically with <code>pytest 9.1.1</code>, <code>27</code> of <code>765</code> passing test functions (<code>3.53%</code>) stayed green under every applicable mutant. <a href="https://github.com/david-engelmann/ostensible/blob/main/docs/STUDY.md"><b>Read the full methodology</b></a>.
</p>

<p align="center">
  Try the compiled Rust Python 3.12 parser, static tautology scanner, and four-operator mutator directly in browser memory with zero server calls on the <a href="https://david-engelmann.github.io/ostensible/playground/"><b>Live WASM Tautology &amp; Mutation Lab</b></a> (six synthetic presets covering all five static rules, <code>conftest.py</code> yield fixtures, and mutant line diffs).
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/david-engelmann/ostensible/main/docs/media/money-shot.gif" alt="ostensible terminal showcase over synthetic examples" width="900">
</p>

<p align="center"><sub>Every terminal line above comes from running the compiled ostensible v0.30.0 release binary against examples/demo_project and examples/agent_written.</sub></p>

## Run it in 30 seconds

Clone the repository into an empty directory, install the prebuilt binary, and run `ostensible` against the bundled `examples/demo_project` fixture (requires `pytest` in your Python environment, and `examples/demo_project` itself is never modified).

```sh
git clone https://github.com/david-engelmann/ostensible.git
cd ostensible
curl -fsSL https://raw.githubusercontent.com/david-engelmann/ostensible/main/install.sh | sh
export PATH="$HOME/.local/bin:$PATH"
ostensible examples/demo_project
```

Running over `examples/demo_project` prints the verbatim `ostensible-report/3` text report below (or sorted-key JSON under `--json`), naming `test_calc.py` as `can_fail` (`9` of `9` mutants killed) and `test_greeter.py` as both a static `mock_return_value` finding and `decorative_candidate`.

```
ostensible report
project - demo_project
schema - ostensible-report/3

static findings
test_greeter.py line 8 - mock_return_value - assertion checks a value read from a mock against the return value the mock was assigned, 42

test file verdicts
test_calc.py - can_fail
  function - test_add_one - can_fail
    this function turned red under 3 of 9 mutants in the fixed panel
    mutant that walked through - calc.py - return_none at line 6 - return value age >= 18
    mutant that walked through - calc.py - return_none at line 10 - return value True
    mutant that walked through - calc.py - compare_invert at line 6 - comparison age >= 18 operator 0
    mutant that walked through - calc.py - bool_negate at line 10 - boolean constant True
    mutant that walked through - calc.py - constant_shift at line 6 - numeric constant 18 moved plus one
    mutant that walked through - calc.py - constant_shift at line 6 - numeric constant 18 moved minus one
  function - test_is_adult_boundary - can_fail
    this function turned red under 4 of 9 mutants in the fixed panel
    mutant that walked through - calc.py - return_none at line 2 - return value x + 1
    mutant that walked through - calc.py - return_none at line 10 - return value True
    mutant that walked through - calc.py - bool_negate at line 10 - boolean constant True
    mutant that walked through - calc.py - constant_shift at line 2 - numeric constant 1 moved plus one
    mutant that walked through - calc.py - constant_shift at line 2 - numeric constant 1 moved minus one
  function - test_enabled - can_fail
    this function turned red under 2 of 9 mutants in the fixed panel
    mutant that walked through - calc.py - return_none at line 2 - return value x + 1
    mutant that walked through - calc.py - return_none at line 6 - return value age >= 18
    mutant that walked through - calc.py - compare_invert at line 6 - comparison age >= 18 operator 0
    mutant that walked through - calc.py - constant_shift at line 2 - numeric constant 1 moved plus one
    mutant that walked through - calc.py - constant_shift at line 2 - numeric constant 1 moved minus one
    mutant that walked through - calc.py - constant_shift at line 6 - numeric constant 18 moved plus one
    mutant that walked through - calc.py - constant_shift at line 6 - numeric constant 18 moved minus one
  this file turned red under 9 of 9 mutants in the fixed panel
test_greeter.py - decorative_candidate
  function - test_fetch_returns_what_it_was_told - decorative_candidate
    decorative candidate - this function stayed green under every applicable mutant in the fixed panel
    mutant that walked through - greeter.py - return_none at line 2 - return value 'hello'
  decorative candidate - every judged function in this file stayed green under every applicable mutant in the fixed panel

A surviving mutant is evidence about this fixed panel only. It does not prove a test is worthless and a killed mutant does not prove a test is strong.
```

## Scope

| ostensible does | ostensible does not |
| --- | --- |
| Scan Python test files and `conftest.py` chains statically for `mock_return_value`, `self_comparison`, `constant_assert`, `tuple_assert`, and `always_truthy_assert` | Execute any Python during the static scan |
| Apply a fixed panel of four mutation families (`return_none`, `compare_invert`, `bool_negate`, `constant_shift`) to code under test in RAII scratch copies | Modify your project in place (each mutant runs in a temporary copy cleaned up on exit or signal) |
| Scope PR gates via `--changed BASE` and `--file PATH`, cap runtime with `--budget SECONDS`, and enforce strict per-file `--timeout` with Unix process-group `SIGKILL` | Claim that a surviving mutant proves a test worthless, or that a killed mutant proves it strong |
| Run instantly with zero Python via `--static-only`, or run `pytest` through `--python`, `.venv`, `VIRTUAL_ENV`, or `python3` with optional `--pytest-arg` passthrough | Sandbox the test suite it runs (use a container or VM for untrusted code) |
| Print text, sorted-key JSON (`ostensible-report/3`), or SARIF 2.1.0 (`--format sarif`) and compile cleanly to `wasm32-unknown-unknown` | Plant 264 defect classes across CI gates or rank tests by runtime value, which `canaryfield` and `greenharvest` do |

## How It Works

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/ostensible/main/docs/media/how-it-works-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/ostensible/main/docs/media/how-it-works-light.svg" alt="How ostensible evaluates a pytest suite" width="900">
  </picture>
</p>

The tool reads the project without writing to it. The static scan reads the test files and `conftest.py` chain as text and names the assertions that cannot fail as written, the ones that check a mock against its own configured value, compare a value to itself, or assert a constant. For the dynamic reading the project is copied into a scratch tree, and the test suite runs there once as it stands to set the baseline. Each mutant of the fixed panel, return_none, compare_invert, bool_negate, and constant_shift, is then applied to the code under test in its own scratch copy, and the tests standing over the mutated function run again. A test that at least one mutant applies to, that stays green under every mutant that applies to it, with its baseline green, is named a decorative candidate, and the report names the mutants that walked through it beside the verdict. A test that no mutant applies to reads as having no applicable mutants.

## Install

Install prebuilt SHA-256 verified archives on Linux (`x86_64` and `aarch64` static `musl` binaries supporting Debian 12, RHEL 9, and Ubuntu 22.04+), macOS, or Windows, use Homebrew, or build from source with Cargo (Rust 1.80 or newer).

```sh
# Linux and macOS (SHA-256 verified archive)
curl -fsSL https://raw.githubusercontent.com/david-engelmann/ostensible/main/install.sh | sh
export PATH="$HOME/.local/bin:$PATH"

# Homebrew (macOS and Linux)
brew install david-engelmann/tap/ostensible

# From crates.io or cargo-binstall
cargo install ostensible --locked
cargo binstall ostensible
```

Windows PowerShell (`x86_64-pc-windows-msvc`, SHA-256 verified).

```powershell
powershell -ExecutionPolicy Bypass -File install.ps1
$env:PATH = "$env:LOCALAPPDATA\ostensible\bin;$env:PATH"
```

## Running it

```
usage: ostensible [--json] [--format FORMAT] [--static-only] [--timeout SECONDS] [--budget SECONDS] [--python PATH] [--changed BASE] [--file PATH] [--pytest-arg ARG] [--check] [--version] [--jobs N] [--completions SHELL] <project>
```

The report prints as text, as sorted-key JSON under `--json` or `--format json`, or as SARIF 2.1.0 under `--format sarif`. Pass `--static-only` to run only the pure-Rust static tautology scan across `--jobs N` worker threads with zero Python subprocesses and zero `pytest` requirement. Under `--check` the run exits at one where the report carries a static finding or a decorative candidate and at zero where it carries neither. The timeout bounds each single test file run strictly and stands at 30 seconds where no flag gives it, killing the full Unix child process group on expiry or interruption (`SIGINT`/`SIGTERM`). `--budget` caps total wall-clock runtime across the run and marks unjudged items `inconclusive`. `--changed BASE` and `--file PATH` scope runs to selected test files and their statically imported source modules. Every dynamic run the tool makes is a `pytest` run under the interpreter named by `--python`, or resolved in order from `<project>/.venv`, then `VIRTUAL_ENV`, then `python3` on `PATH`, forwarding any repeatable `--pytest-arg` flags. Virtual environment, build, cache, and `node_modules` trees are left out of test discovery and the scratch copies, and test naming settings are read from the one config source `pytest` itself would use.

## CLI Reference

```
usage: ostensible [--json] [--format FORMAT] [--static-only] [--timeout SECONDS] [--budget SECONDS] [--python PATH] [--changed BASE] [--file PATH] [--pytest-arg ARG] [--check] [--version] [--jobs N] [--completions SHELL] <project>
```

- `-h, --help` shows the help text and exits at zero.
- `--json` prints the report as JSON instead of text (alias for `--format json`).
- `--format FORMAT` selects `text`, `json`, or `sarif` output (default `text`).
- `--static-only` runs only the pure-Rust static tautology scan with no `pytest` execution.
- `--timeout SECONDS` sets the strict timeout in seconds for each single test file run, standing at 30 where no flag gives it.
- `--budget SECONDS` sets a total wall-clock budget in seconds across the analysis before marking remaining files inconclusive.
- `--python PATH` names the interpreter that runs the tests, standing resolved from the project and the environment where no flag gives it.
- `--changed BASE` scopes the run to test files added, modified, or untracked relative to git ref `BASE` and mutates only their statically imported source modules.
- `--file PATH` scopes the run to the named test file and its statically imported source modules (repeatable).
- `--pytest-arg ARG` forwards an extra argument to every `pytest` invocation ahead of the target path (repeatable).
- `--check` exits at one where the report carries a static finding or a decorative candidate and at zero where it carries neither.
- `-V, --version` prints the version and exits at zero.
- `--jobs N` runs the independent runs of the analysis across N worker threads, standing at one where no flag gives it.
- `--completions SHELL` prints a shell completion script for `bash`, `zsh`, `fish`, or `powershell` and exits at zero.

A usage refusal prints the usage line and the refusal's named cause to stderr and exits at two. A project directory that does not stand, an invalid `--changed` ref or `--file` path, and an interpreter that cannot import pytest also refuse at two with their cause named on stderr.

## Schema

The report carries the format identifier `ostensible-report/3` and prints as text or as sorted key JSON under `--json`. The document's top level carries the project name, the schema identifier, the static findings, and the verdicts, and carries the collection settings and their source where non-default test naming settings apply, optional budget fields (`budget_seconds`, `budget_exhausted`) when `--budget` is supplied, optional `scope` metadata when `--changed` or `--file` scopes the run, and the `skipped_files` record when the analysis set a file aside, each entry carrying the file's path and the reason it was set aside. Each static finding carries a detail, a kind, a line, and a path. Each verdict carries its path, its status, its no tests, whole file, and partial selection standings, the ordered names of its test functions, a verdict for each function, and the file's mutants with the surviving subset standing beside them. The full statement of the format stands in docs/FORMATS.md.

## Verification and Performance

Run the full local verification gate from a clean checkout (`pytest 9.1.1` on `PATH` for dynamic runner suites).

```sh
cargo test --locked
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo check --locked --target wasm32-unknown-unknown --lib
cargo test --manifest-path playground/Cargo.toml --locked
cargo run --release --example bench
cargo package --locked
```

| Stage | Mechanism | Measured Throughput / Isolation |
| --- | --- | --- |
| Upward config discovery | Pure-Rust TOML and INI readers across 7 `pytest 9.1.1` sources | Sub-millisecond upward walk, zero Python spawn |
| Static tautology scan | Pure-Rust Python 3.12 lexer, AST parser, NFKC normalizer, and `conftest.py` dataflow | `118 files/sec` (`16.893 ms/pair` on `examples/demo_project`), zero code execution |
| AST mutant generation | 4 deterministic operators (`return_none`, `compare_invert`, `bool_negate`, `constant_shift`) | `695 mutants/sec` (`12.951 ms/run`), `inspect_source_str` at `20.868 ms/run` |
| Dynamic mutation panel | Batched JUnit scratch copies across `--jobs N`, Unix PGID kill, `--budget`, `--changed` | `15.292 s` (`jobs=1`) vs `6.094 s` (`jobs=4`, `2.51x`) on `examples/demo_project` |
| 500-package PyPI sweep | Pure-Rust `--static-only --jobs 8` with cached `conftest.py` validation | `148.5 files/sec` (`3,021.5 funcs/sec`), `99.88%` CPython 3.12 parity |

## The Gate Truth Suite

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/ostensible/main/docs/media/gate-truth-arc-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/ostensible/main/docs/media/gate-truth-arc-light.svg" alt="Gate Truth verification suite architecture" width="900">
  </picture>
</p>

| Tool | Question answered | Primary evidence |
| --- | --- | --- |
| [stillgate](https://github.com/david-engelmann/stillgate) | Did the required check actually run? | Branch protection, Rulesets, workflow YAML, and job history |
| [finaltree](https://github.com/david-engelmann/finaltree) | What tree did CI actually evaluate? | Commit and tree lineage across merge queues |
| [blindgate](https://github.com/david-engelmann/blindgate) | What files did the gate actually read? | Linux `strace` descriptor and path reconstruction |
| [ostensible](https://github.com/david-engelmann/ostensible) | Can the test actually fail? | Static tautology scan and 4-family `pytest` mutants |
| [canaryfield](https://github.com/david-engelmann/canaryfield) | Does the harness catch planted defects? | 264 seeded Python defect classes across real gates |
| [greenharvest](https://github.com/david-engelmann/greenharvest) | Which tests earn their CI runtime? | Marginal defect-catch value per second of execution |

## Documentation

| If you want to... | Read |
| --- | --- |
| Browse the searchable 17-chapter handbook | [Published documentation](https://david-engelmann.github.io/ostensible/) |
| Read the 500-package PyPI empirical study | [500-Package PyPI Study](https://github.com/david-engelmann/ostensible/blob/main/docs/STUDY.md) |
| Try the browser WASM Tautology &amp; Mutation Lab | [Playground Guide](https://github.com/david-engelmann/ostensible/blob/main/docs/PLAYGROUND.md) |
| Wire up the GitHub Action or existing CI jobs | [GitHub Actions and CI](https://github.com/david-engelmann/ostensible/blob/main/docs/CI.md) |
| Install, configure Python, and read verdicts | [Operator Guide](https://github.com/david-engelmann/ostensible/blob/main/docs/GUIDE.md) and [CLI Reference](https://github.com/david-engelmann/ostensible/blob/main/docs/CLI.md) |
| Review parser bounds, PGID teardown, and WASM execution | [Architecture](https://github.com/david-engelmann/ostensible/blob/main/docs/ARCHITECTURE.md) and [Benchmarks](https://github.com/david-engelmann/ostensible/blob/main/docs/BENCHMARKS.md) |
| Integrate JSON or text schemas into downstream tooling | [Wire Formats](https://github.com/david-engelmann/ostensible/blob/main/docs/FORMATS.md) |
| Compare `ostensible` against coverage, linters, and mutators | [Comparison](https://github.com/david-engelmann/ostensible/blob/main/docs/COMPARISON.md) and [FAQ](https://github.com/david-engelmann/ostensible/blob/main/docs/FAQ.md) |
| Review threat boundaries, roadmap, and contribution gates | [Security Policy](https://github.com/david-engelmann/ostensible/blob/main/SECURITY.md), [Roadmap](https://github.com/david-engelmann/ostensible/blob/main/ROADMAP.md), and [Contributing](https://github.com/david-engelmann/ostensible/blob/main/CONTRIBUTING.md) |

## Status

The report format stands pinned at `ostensible-report/3`. The two committed demo reports (`examples/demo_report.{txt,json}` and `examples/agent_written_report.{txt,json}`) regenerate byte identical on every head, and a change that moves them is a finding until a contract states it. The slice by slice record stands in [CONTRACT.md](CONTRACT.md), and shipped and planned milestones stand in [ROADMAP.md](ROADMAP.md).

## Licence

MIT. See LICENSE.
