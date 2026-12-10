# Ostensible Roadmap

This roadmap tracks shipped milestones and planned launch follow-ups under the contract-first program in [CONTRACT.md](https://github.com/david-engelmann/ostensible/blob/main/CONTRACT.md). Closed round records live in the program records repository.

## Shipped (`v0.19.0` through `v0.26.1`)

- **Core pure-Rust engine (`v0.19.0`, PORT1 through PORT24)** Zero-dependency CPython 3.12 lexer, parser, NFKC normalizer, `ast.unparse`-compatible expression renderer, `conftest.py` static tautology chain analysis (`mock_return_value`, `self_comparison`, `constant_assert`), four-operator source mutator (`return_none`, `compare_invert`, `bool_negate`, `constant_shift`), and deterministic `ostensible-report/3` text and JSON reporting.
- **Operator essentials (`v0.20.0` through `v0.23.0`, PORT25 through PORT28)** `--python` interpreter resolution across `.venv`, `VIRTUAL_ENV`, and `python3`, excluded build/cache trees, `-V` / `--version`, `--check` CI policy exit code, specific argument refusal causes, checksum-verifying `install.sh`, and `mdBook` handbook.
- **Batched execution and completions (`v0.24.0` and `v0.25.0`, PORT29 and PORT30)** JUnit XML whole-file batching, `--jobs` worker concurrency, TTY progress lines, canonical macOS/Unix symlink containment, sanitized relative `collection_settings_source` labels, syntax/UTF-8 resilience, and `--completions` for `bash`, `zsh`, `fish`, and `powershell`.
- **Dev-cycle hardening and launch perfection (`v0.26.0` and `v0.26.1`, PORT31 and PORT32)** Strict per-file `--timeout` enforcement with Unix process-group `SIGKILL`, Linux `PR_SET_PDEATHSIG`, Unix stale-scratch startup sweep, `SIGINT`/`SIGTERM`/panic teardown of child groups and scratch directories, `--budget` wall-clock cap with per-file `budget_exhausted` reasons, `--changed` (with resolved `base_sha`) and `--file` PR scoping with fail-safe source fallback, repeatable `--pytest-arg` pass-through, pure-memory `wasm32-unknown-unknown` inspection and browser Tautology Lab, static `musl` Linux binaries verified across `debian:12`/`ubuntu:22.04`/`almalinux:9`, reusable `action.yml`, `install.ps1`, Homebrew formula, throughput benchmark, agent plugins, deterministic media, and 16-chapter handbook.

## Planned Beyond `v0.26.1`

- **Registry distribution** Maintain live `crates.io` releases via OIDC Trusted Publishing and automated Homebrew formula SHA-256 updates on release tags.
- **Static tautology rules** Evaluate opt-in tautology patterns for additional assertion helpers without breaking `ostensible-report/3` compatibility.
- **Gate Truth fleet integration** Expand end-to-end workflows pairing `stillgate`, `finaltree`, `blindgate`, `ostensible`, `canaryfield`, and `greenharvest`.
