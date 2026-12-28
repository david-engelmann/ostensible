# Changelog

All notable changes to ostensible are recorded in this file.

## 0.30.0 on 2026-12-28

- Add zero-Python parallel `--static-only` scan mode with cached `conftest.py` readings, skipping `pytest` probing and scratch directory creation while retaining `ostensible-report/3` JSON (`PORT37-1`).
- Add `--format text|json|sarif` (keeping `--json` as an alias for `--format json`) with deterministic SARIF 2.1.0 output, shell completions across all four shells, and `static-only` plus `sarif-out` support in `action.yml` (`PORT37-2`).
- Add precision-gated `tuple_assert` and `always_truthy_assert` static tautology rules across `pyscan`, `report`, and `playground`, and record the rejection of `swallowed_assert` after pilot false-positive auditing (`PORT37-3`).
- Repair three Python 3.12 parser parity bugs exposed by scanning 500 popular PyPI packages (unparenthesized tuple and starred `yield`, trailing commas in parenthesized target lists, and leading-zero checks on float, imaginary, and all-zero integer literals), cutting parser skips from `373` to `55` (`99.88%` CPython 3.12 parity) (`PORT37-4`).
- Publish the 500-package PyPI empirical study in `docs/STUDY.md` (17-chapter handbook), upgrade the live WASM Lab with synthetic presets for all five static rules and the verified study panel, regenerate brand visuals and profile cards, and incorporate `PORT33` through `PORT36` (`skipped_files`, `__test__` standings, and sequence pattern starred-element counts) into the `0.30.0` crate release.

## 0.26.1 on 2026-12-10

- Bind Linux `pytest` child processes with `PR_SET_PDEATHSIG` (`SIGKILL`) and parent-PID guard so uncatchable `SIGKILL` of `ostensible` never orphans children on Linux, and sweep stale dead-PID `ostensible-<pid>-<seq>` temp directories on Unix startup (`PORT32-1`).
- Distinguish `--budget` expiry cleanly from child timeouts via optional per-file `FileVerdict.inconclusive_reason` (`"reason": "budget_exhausted"` in JSON and indented `inconclusive - budget exhausted before this file finished` text line) while preserving byte-identical unbudgeted reports (`PORT32-2`).
- Include resolved 40-character `scope.base_sha` (`scope base - <base> (<sha>)` in text) alongside `--changed` runs, and fall back fail-safe to all project sources when scoped import parsing and stem matching resolve zero local modules (`PORT32-3`).
- Document Windows best-effort child termination and RAII cleanup, partial `--check` semantics under `--budget`, and shallow-clone `fetch-depth: 0` guidance, align 16-chapter handbook references, add existing-CI workflow verification in `ci.yml`, and gate releases on a 6-cell `debian:12`, `ubuntu:22.04`, and `almalinux:9` Linux container smoke matrix in `release.yml` (`PORT32-4`).

## 0.26.0 on 2026-12-10

- Enforce `--timeout SECONDS` strictly per single `pytest` file invocation (retiring the item-count multiplier) and fix `whole_file` baseline timeouts to report `inconclusive` (`PORT31-1`).
- Spawn Unix `pytest` children in isolated process groups (`process_group(0)`) with `stdin` bound to null, killing the full process group on timeout and on `SIGINT`/`SIGTERM`/`Drop` alongside RAII cleanup of every `ostensible-*` scratch directory (`PORT31-2`).
- Add `--budget SECONDS` to cap total wall-clock runtime, marking unjudged files and functions `inconclusive` and recording additive `budget_seconds` and `budget_exhausted` metadata (`PORT31-3`).
- Add `--changed BASE` and repeatable `--file PATH` PR scoping, judging only selected test files and mutating only their statically imported source modules with additive `scope` metadata (`PORT31-4`).
- Add repeatable `--pytest-arg ARG` pass-through for extra `pytest` flags in existing CI jobs (`PORT31-5`).
- Add `#[cfg(target_arch = "wasm32")]` inline parser/scanner/unparser execution and pure-memory `inspect_source_str` API (`PORT31-6`).
- Ship zero-server browser WASM Tautology & Mutation Lab (`playground/`), `examples/bench.rs`, reusable `action.yml`, Windows `install.ps1`, rename Linux release archives from `*-unknown-linux-gnu.tar.gz` to portable static `*-unknown-linux-musl.tar.gz` (`x86_64` and `aarch64`), update `install.sh`, add Homebrew formula, agent skill/plugins, deterministic brand media, 16-chapter handbook, SLSA attestation on `SHA256SUMS`, and OIDC `crates.io` Trusted Publishing (`PORT31-7`).

## 0.25.0 on 2026-12-03

- Add `--completions bash|zsh|fish|powershell` shell completion generation (`PORT30`).
- Align the JSON schema identifier to `ostensible-report/3` and the text report header to `ostensible report` (`PORT30`).
- Resolve symlinked ancestor directories in `copy_link` so in-project directory symlinks copy cleanly on macOS and Unix, and scope dot-prefixed folder exclusion to paths inside `<project>` (`PORT30`).
- Sanitize upward `collection_settings_source` labels to relative parent walks (`..`, `../..`) so raw host paths never enter reports, and skip unreadable or unparseable `.py` files during whole-project analysis rather than aborting sibling test files (`PORT30`).
- Harden CI with explicit `contents: read` permissions, `cargo clippy --all-targets -- -D warnings`, `cargo-deny`, and macOS and Windows runner matrices, and make release `.tar.gz` archives byte-deterministic (`mtime=0`) without duplicate trigger races.

## 0.24.0 on 2026-11-30

- Batch per-file `pytest` baseline and mutant runs through JUnit XML outcome parsing and add `--jobs N` worker concurrency (`PORT29`).

## 0.23.0 on 2026-11-28

- Bring storefront `README.md` CLI reference, exit codes, and schema summary in line with `PORT26` and `PORT27`, pinned by `tests/readme_pins.rs` (`PORT28`), alongside published `mdBook` documentation and media assets.

## 0.22.0 on 2026-11-26

- Add `-V` and `--version`, `--check` CI policy exit code (`1` on static findings or `decorative_candidate` verdicts), and specific CLI refusal causes (`PORT27`).

## 0.21.0 on 2026-11-24

- Add `--python PATH`, automatic `<project>/.venv` and `VIRTUAL_ENV` interpreter resolution, pre-flight `import pytest` verification, and exclusion of virtualenv, build, cache, and `node_modules` trees from discovery and scratch copies (`PORT25`, `PORT26`).

## 0.20.0 on 2026-11-23

- Complete `Cargo.toml` package metadata, `.crate` archive `exclude` rules, operator guide `docs/GUIDE.md`, checksum-verifying `install.sh`, `SECURITY.md`, `CONTRIBUTING.md`, `deny.toml`, and multi-platform GitHub Release workflow.

## 0.19.0 on 2026-11-21

- Complete the Rust port through `PORT24` across 33 closed verification rounds, retiring the legacy Python implementation while preserving byte-identical `ostensible-report/3` text and JSON reports.
- Carry upward-searched `pytest` collection settings across all seven `pytest 9.1.1` sources (`pytest.toml`, `.pytest.toml`, `pytest.ini`, `.pytest.ini`, `pyproject.toml` `[tool.pytest]` and `[tool.pytest.ini_options]`, `tox.ini`, and `setup.cfg`), `conftest.py` static tautology chain analysis (`mock_return_value`, `self_comparison`, `constant_assert`), `yield` and `yield from` fixture delegation, and the four-family mutation panel (`return_none`, `compare_invert`, `bool_negate`, `constant_shift`).
