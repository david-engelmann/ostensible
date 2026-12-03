# Changelog

All notable changes to ostensible are recorded in this file.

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
