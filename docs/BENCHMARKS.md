# Benchmarks

`examples/bench.rs` measures pure-Rust parsing, static tautology scanning, selectable item discovery, four-operator mutant generation, combined in-memory WASM inspection (`inspect_source_str`), and optional end-to-end batched `pytest` execution over `examples/demo_project`.

## Running the Benchmark

```sh
cargo run --release --example bench
```

## Measured Throughput

Measured on Apple Silicon (`macOS`, `rustc 1.100.0`, `pytest 9.1.1` on `examples/demo_project`)

| Stage | Operation | Throughput | Notes |
| --- | --- | --- | --- |
| Static tautology scan | `scan_source` pair (`test_calc.py` + `test_greeter.py`) | `118 files/sec` (`16.893 ms/pair`) | Zero Python spawn |
| Item selection | `selectable_test_items` (`test_calc.py`) | `606 files/sec` (`1.649 ms/run`) | Pure-Rust AST walk |
| Mutant generation | `generate_mutants` (`calc.py`, 9 mutants) | `695 mutants/sec` (`12.951 ms/run`) | 4 deterministic operators |
| Combined WASM inspection | `inspect_source_str` | `48 inspections/sec` (`20.868 ms/run`) | Backs browser playground |
| End-to-end `pytest` sweep | `analyse_project_with_jobs` (`jobs=1` vs `jobs=4`) | `15.292 s` -> `6.094 s` (`2.51x`) | 2 test files, 10 mutant runs |
| 500-package PyPI static sweep | `ostensible --static-only --jobs 8` | `148.5 files/sec` (`3,021.5 funcs/sec`) | `21,303` test files, `433,493` test functions in `143.47 s` |
