# CLI Reference

```sh
usage: ostensible [--json] [--format FORMAT] [--static-only] [--timeout SECONDS] [--budget SECONDS] [--python PATH] [--changed BASE] [--file PATH] [--pytest-arg ARG] [--check] [--version] [--jobs N] [--completions SHELL] <project>
```

## Options

| Flag | Default | Meaning |
| --- | --- | --- |
| `-h`, `--help` | Off | Print help summary and exit `0`. |
| `-V`, `--version` | Off | Print `ostensible <version>` and exit `0`. |
| `--json` | Off | Alias for `--format json`. Emit sorted-key `ostensible-report/3` JSON instead of text. |
| `--format FORMAT` | `text` | Choose output format `text`, `json`, or `sarif` (SARIF 2.1.0 for GitHub Code Scanning). Last flag wins against `--json`. |
| `--static-only` | Off | Run only the pure-Rust static tautology scanner with zero Python subprocesses, zero `pytest` requirement, and zero scratch directories. |
| `--timeout SECONDS` | `30` | Strict per-invocation deadline in seconds for each baseline or mutant `pytest` run. Kills the child process group on Unix and kills the child best-effort on Windows. |
| `--budget SECONDS` | Unbounded | Total wall-clock budget in seconds across the analysis. Marks unjudged files and functions `inconclusive` (`"reason": "budget_exhausted"`) once exhausted. |
| `--python PATH` | Auto | Python interpreter used for `pytest`. Defaults to `<project>/.venv`, then `VIRTUAL_ENV`, then `python3` on `PATH`. |
| `--changed BASE` | Off | Scope analysis to test files added, modified, copied, renamed, or untracked relative to the merge-base with git ref `BASE` (requires full git history such as `fetch-depth: 0` in CI), mutating imported modules or falling back fail-safe to all sources. |
| `--file PATH` | Off | Explicitly judge the named test file and its imported source modules (falling back fail-safe to all sources if unresolved). Repeatable. |
| `--pytest-arg ARG` | None | Forward an extra argument (such as `-m`, `smoke`, `-k`, or `--tb=short`) to every `pytest` invocation. Repeatable. |
| `--check` | Off | Print the full report unchanged, then exit `1` if any static finding or `decorative_candidate` file verdict stands. Under `--budget`, unjudged `inconclusive` files never trigger exit `1`, while completed static findings or `decorative_candidate` files still fail at `1`. |
| `--jobs N` | `1` | Run independent baseline and mutant `pytest` runs (or static-only file scans) across `N` worker threads. |
| `--completions SHELL` | Off | Print shell completion script for `bash`, `zsh`, `fish`, or `powershell` and exit `0`. |

## Exit Codes and Platform Teardown

- `0` Analysis completed cleanly (or `--help`, `--version`, or `--completions` printed). Under `--check`, zero static findings and zero `decorative_candidate` files stood (including partial `--budget` runs with no completed violations).
- `1` Under `--check`, at least one static finding or `decorative_candidate` file verdict was reported (including partial `--budget` runs).
- `2` Usage error (prints the usage line and exact refusal cause to stderr, including invalid `--format` choices), missing `<project>`, invalid `--changed` ref or `--file` path, unreadable project tree, or (when `--static-only` is absent) an interpreter that cannot import `pytest`.
- `128 + signal` Interrupted by `SIGINT` (`130`) or `SIGTERM` (`143`) on Unix after killing every active child process group and removing active scratch directories.

On Linux, spawned `pytest` children also bind `PR_SET_PDEATHSIG` (`SIGKILL`) so an uncatchable `SIGKILL` of `ostensible` terminates them promptly, and Unix startups sweep any dead-PID `ostensible-<pid>-<seq>` temp folders left behind by crashes. On Windows, timeout and drop teardown use best-effort `Child::kill()` plus RAII `ScratchGuard` directory cleanup (no Job Object wrapper is used).
