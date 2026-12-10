# Examples

Two fixtures ship with the repository. Both reports in this folder were captured from a release build of the tool. Re-run the commands to refresh them.

## `demo_project`

`examples/demo_project` mixes tests that can fail with one decorative test. `test_calc.py` asserts real behavior of `calc.py`. `test_greeter.py` configures a mock to return 42, calls the mock, and asserts it returned 42.

```
ostensible examples/demo_project
```

The captured text report is `examples/demo_report.txt`. In that run, `test_calc.py` reads `can_fail` and the file turned red under 9 of 9 mutants. `test_greeter.py` reads `decorative_candidate`, and the static scan names `mock_return_value` at `test_greeter.py` line 8. `--check` exits at 1.

```
ostensible --check examples/demo_project
```

## `agent_written`

`examples/agent_written` holds three tests of the shapes a coding agent writes to make a suite look covered. One asserts a mock against its own configured value. One calls `label()` and then asserts `value == value`. One calls `label()` and then asserts `True`.

```
ostensible examples/agent_written
```

The captured text report is `examples/agent_written_report.txt`, and the JSON report is `examples/agent_written_report.json`. The static scan prints one `mock_return_value`, one `self_comparison`, and one `constant_assert`. Every function, and the file, reads `decorative_candidate`. The one mutant that applied, `return_none` at `widget.py` line 2, walked through all three tests. `--check` exits at 1. Without `--check` the same report exits at 0.

```
ostensible --check examples/agent_written
```

## `bench.rs`

`examples/bench.rs` measures static tautology scanning, item selection, four-operator mutant generation, pure-memory `inspect_source_str`, and parallel `--jobs` throughput against `examples/demo_project`.

```
cargo run --release --example bench
```
