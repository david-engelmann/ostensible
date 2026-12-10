# Bundled Examples

Ostensible ships two synthetic Python projects and their committed byte-identical `ostensible-report/3` reports under `examples/`, plus a reproducible Rust throughput benchmark.

## `examples/demo_project` (Mixed Real and Mock Tests)

- `calc.py` and `test_calc.py` Real unit tests where every function kills mutants (`can_fail`, 9 of 9 mutants killed at file level).
- `greeter.py` and `test_greeter.py` A mock-only test (`test_fetch_returns_what_it_was_told`) flagged statically as `mock_return_value` and dynamically as `decorative_candidate` because `return_none` on `greeter.py` line 2 walks through undetected.
- Committed reports `examples/demo_report.txt` and `examples/demo_report.json`.

## `examples/agent_written` (Three Classic AI Tautologies)

- `widget.py` and `test_widget.py` Demonstrates all three static tautology patterns side by side (`mock_return_value` at line 10, `self_comparison` at line 15, `constant_assert` at line 20). Every test calls `label()` yet stays green when `label()` mutates to `return None`.
- Committed reports `examples/agent_written_report.txt` and `examples/agent_written_report.json`.

## `examples/bench.rs` (Throughput Benchmark)

Run `cargo run --release --example bench` to reproduce static scan, item selection, mutant generation, and `--jobs` speedup measurements on your machine.
