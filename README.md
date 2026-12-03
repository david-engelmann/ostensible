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
  <a href="https://github.com/david-engelmann/ostensible/blob/main/docs/GUIDE.md"><b>Operator Guide</b></a> |
  <a href="https://david-engelmann.github.io/ostensible/">Published Docs</a> |
  <a href="https://github.com/david-engelmann/ostensible/tree/main/examples">Examples</a> |
  <a href="https://github.com/david-engelmann/ostensible/blob/main/docs/ARCHITECTURE.md">Architecture</a> |
  <a href="https://github.com/david-engelmann/ostensible/blob/main/docs/FORMATS.md">Wire Formats</a> |
  <a href="https://github.com/david-engelmann/ostensible/blob/main/docs/COMPARISON.md">Comparison</a> |
  <a href="https://github.com/david-engelmann/ostensible/blob/main/docs/FAQ.md">FAQ</a> |
  <a href="https://github.com/david-engelmann/ostensible/releases">Releases</a>
</p>

<p align="center">
  <a href="https://github.com/david-engelmann/ostensible/actions/workflows/ci.yml"><img src="https://github.com/david-engelmann/ostensible/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://david-engelmann.github.io/ostensible/"><img src="https://img.shields.io/badge/docs-GitHub%20Pages-0284c7" alt="Published docs"></a>
  <a href="https://github.com/david-engelmann/ostensible/blob/main/Cargo.toml"><img src="https://img.shields.io/badge/MSRV-1.80-informational" alt="MSRV 1.80"></a>
  <a href="https://github.com/david-engelmann/ostensible/blob/main/LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT License"></a>
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/david-engelmann/ostensible/main/docs/media/money-shot.gif" alt="ostensible terminal showcase over synthetic examples" width="900">
</p>

<p align="center"><sub>Every terminal line above comes from running the ostensible release binary against examples/demo_project.</sub></p>

## What this is

Agent written suites flood repos with tests that cannot fail for a real reason, including tests that assert a mock returns what the mock was told to return. Ostensible applies a fixed panel of small, fast mutations per test file and reports the tests that stayed green under every applicable mutant. A decorative test is named in plain language on the pull request, next to the mutant that walked through it. The boundary with its siblings is one sentence. Ostensible asks whether a test can fail, canaryfield asks whether the harness catches planted defects, greenharvest asks which tests earn their runtime.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/ostensible/main/docs/media/how-it-works-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/ostensible/main/docs/media/how-it-works-light.svg" alt="How ostensible evaluates a pytest suite" width="900">
  </picture>
</p>

## Scope

| ostensible does | ostensible does not |
| --- | --- |
| Scan Python test files statically for assertions that only check a mock against its own configured value | Execute any Python during the static scan |
| Apply a fixed panel of four mutation families (`return_none`, `compare_invert`, `bool_negate`, `constant_shift`) to the code under test in scratch copies | Modify your project in place (each mutant runs in a temporary copy) |
| Name each test that stayed green under every applicable mutant, next to the mutants that walked through it | Claim that a surviving mutant proves a test worthless, or that a killed mutant proves it strong (verdicts cover this fixed panel only) |
| Run `pytest` through the interpreter you name with `--python`, or through the one it resolves from the project | Sandbox the test suite it runs (use a container or VM for untrusted code) |
| Print a text report or sorted-key JSON (`cantfail-report/3`) | Plant defects across real gates or rank tests by runtime value, which `canaryfield` and `greenharvest` do |

## How It Works

The tool reads the project without writing to it. The static scan reads the test files as text and names the assertions that cannot fail as written, the ones that check a mock against its own configured value, compare a value to itself, or assert a constant. For the dynamic reading the project is copied into a scratch tree, and the test suite runs there once as it stands to set the baseline. Each mutant of the fixed panel, return_none, compare_invert, bool_negate, and constant_shift, is then applied to the code under test in its own scratch copy, and the tests standing over the mutated function run again. A test that at least one mutant applies to, that stays green under every mutant that applies to it, with its baseline green, is named a decorative candidate, and the report names the mutants that walked through it beside the verdict. A test that no mutant applies to reads as having no applicable mutants.

## Install

Install from source with Cargo (Rust 1.80 or newer) or via `cargo-binstall` and the checksum-verifying installer script on releases carrying prebuilt archives (`v0.20.0` onward).

```sh
cargo install --git https://github.com/david-engelmann/ostensible --locked
```

```sh
curl -fsSL https://raw.githubusercontent.com/david-engelmann/ostensible/main/install.sh | sh
export PATH="$HOME/.local/bin:$PATH"
cargo binstall --git https://github.com/david-engelmann/ostensible ostensible
```

From a local checkout, `cargo build --release --locked` places the binary at `target/release/ostensible` (Windows `.zip` archives ship on the [Releases](https://github.com/david-engelmann/ostensible/releases) page).

## Quickstart

Ostensible runs `pytest` through the interpreter given by `--python`. Without the flag it uses the project's own `.venv` interpreter, then the active `VIRTUAL_ENV`, then `python3` on `PATH`, and it exits with code `2` before any analysis if that interpreter cannot import `pytest`. Install `pytest` into the environment ostensible will use (avoiding `pip install -e .` on `src/` layouts in favour of `pythonpath = ["src"]` in `pyproject.toml` so scratch copies import mutated code), then clone this repository to try the bundled `examples/demo_project` or pass your own project folder.

```sh
git clone https://github.com/david-engelmann/ostensible.git
cd ostensible
ostensible examples/demo_project
```

Running over `examples/demo_project` prints the verbatim `cantfail-report/3` text report below (or sorted-key JSON under `--json`).

```
cantfail report
project - demo_project
schema - cantfail-report/3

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

## Running it

```
usage: ostensible [--json] [--timeout SECONDS] [--python PATH] [--check] [--version] [--jobs N] [--completions SHELL] <project>
```

The report prints as text, or as JSON under `--json`. Under `--check` the run exits at one where the report carries a static finding or a decorative candidate and at zero where it carries neither. The timeout bounds each single test file run and stands at 30 seconds where no flag gives it. Every run the tool makes is a `pytest` run under the interpreter named by `--python`, or resolved in order from `<project>/.venv`, then `VIRTUAL_ENV`, then `python3` on `PATH`. Virtual environment, build, cache, and `node_modules` trees are left out of test discovery and the scratch copies. The test naming settings are read from the one config source `pytest` itself would use.

## CLI Reference

```
usage: ostensible [--json] [--timeout SECONDS] [--python PATH] [--check] [--version] [--jobs N] [--completions SHELL] <project>
```

- `-h, --help` shows the help text and exits at zero.
- `--json` prints the report as JSON instead of text.
- `--timeout SECONDS` sets the timeout in seconds for each single test file run, standing at 30 where no flag gives it.
- `--python PATH` names the interpreter that runs the tests, standing resolved from the project and the environment where no flag gives it.
- `--check` exits at one where the report carries a static finding or a decorative candidate and at zero where it carries neither.
- `-V, --version` prints the version and exits at zero.
- `--jobs N` runs the independent runs of the analysis across N worker threads, standing at one where no flag gives it.
- `--completions SHELL` prints a shell completion script for `bash`, `zsh`, `fish`, or `powershell` and exits at zero.

A usage refusal prints the usage line and the refusal's named cause to stderr and exits at two. A project directory that does not stand, and an interpreter that cannot import pytest, also refuse at two with their cause named on stderr.

## Schema

The report carries the format identifier `cantfail-report/3`, preserved across the project's rename, and prints as text or as sorted key JSON under `--json`. The document's top level carries the project name, the schema identifier, the static findings, and the verdicts, and carries the collection settings and their source where non-default test naming settings apply. Each static finding carries a detail, a kind, a line, and a path. Each verdict carries its path, its status, its no tests, whole file, and partial selection standings, the ordered names of its test functions, a verdict for each function, and the file's mutants with the surviving subset standing beside them. The full statement of the format stands in docs/FORMATS.md.

## Verification and Performance

Run the full local verification gate from a clean checkout.

```sh
cargo test --locked
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo package --locked
```

| Stage | Mechanism | Complexity and Isolation |
| --- | --- | --- |
| Upward config discovery | Pure-Rust TOML and INI readers across 7 `pytest 9.1.1` sources | Sub-millisecond upward directory walk, zero Python spawn |
| Static tautology scan | Pure-Rust Python 3.12 lexer, AST parser, NFKC normalizer, and `conftest.py` dataflow | Zero untrusted code execution, linear in test-tree size |
| Dynamic mutation panel | 4 operators (`return_none`, `compare_invert`, `bool_negate`, `constant_shift`) in batched JUnit scratch copies across `--jobs N` | `1` batched baseline run + `M` batched mutant runs per test file (`10` `pytest` runs on `test_calc.py` and `2` on `test_greeter.py` on `examples/demo_project`) |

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
| [canaryfield](https://github.com/david-engelmann/canaryfield) | Does the harness catch planted defects? | 260+ seeded Python defect classes across real gates |
| [greenharvest](https://github.com/david-engelmann/greenharvest) | Which tests earn their CI runtime? | Marginal defect-catch value per second of execution |

## Documentation

| If you want to... | Read |
| --- | --- |
| Browse the searchable handbook with diagrams | [Published documentation](https://david-engelmann.github.io/ostensible/) |
| Install, configure CI workflows, and run day-two operations | [Operator Guide](https://github.com/david-engelmann/ostensible/blob/main/docs/GUIDE.md) |
| Understand parser bounds, engine phases, and containment invariants | [Architecture](https://github.com/david-engelmann/ostensible/blob/main/docs/ARCHITECTURE.md) |
| Integrate JSON or text schemas into downstream tooling | [Wire Formats](https://github.com/david-engelmann/ostensible/blob/main/docs/FORMATS.md) |
| Compare `ostensible` against existing linters, coverage, and mutators | [Comparison](https://github.com/david-engelmann/ostensible/blob/main/docs/COMPARISON.md) and [FAQ](https://github.com/david-engelmann/ostensible/blob/main/docs/FAQ.md) |
| Review threat boundaries, vulnerability reporting, and contribution gates | [Security Policy](https://github.com/david-engelmann/ostensible/blob/main/SECURITY.md) and [Contributing](https://github.com/david-engelmann/ostensible/blob/main/CONTRIBUTING.md) |

## Status

The report format stands pinned at `cantfail-report/3`. The two committed demo reports regenerate byte identical on every head, and a change that moves them is a finding until a contract states it. The slice by slice record of how the surface was built stands in the closing entries of CONTRACT.md, and the open work stands in the launch plan the contract cites.

## Licence

MIT. See LICENSE.
