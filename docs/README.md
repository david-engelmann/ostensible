# ostensible Documentation

Ostensible asks whether a test can fail by combining a pure-Rust static mock and tautology scanner with a four-family `pytest` mutation panel.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/ostensible/main/docs/media/how-it-works-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/ostensible/main/docs/media/how-it-works-light.svg" alt="How ostensible works" width="900">
  </picture>
</p>

## Handbook Contents

- [Operator Guide](GUIDE.md) Installation, environment setup, static patterns, four-operator panel, and worked examples.
- [CLI Reference](CLI.md) Every flag, default, and exit code.
- [GitHub Actions and CI](CI.md) Reusable composite GitHub Action and existing CI job walkthrough.
- [WASM Playground](PLAYGROUND.md) Zero-server browser Tautology and Mutation Lab built on `wasm32-unknown-unknown`.
- [Examples](EXAMPLES.md) Bundled synthetic suites (`examples/demo_project`, `examples/agent_written`) and `examples/bench.rs`.
- [Architecture](ARCHITECTURE.md) Pipeline stages, parser bounds, Unix PGID teardown, and Gate Truth suite boundaries.
- [Benchmarks](BENCHMARKS.md) Measured Rust parser, scanner, mutator, and parallel `pytest` throughput.
- [Wire Formats](FORMATS.md) Deterministic JSON and human-readable `ostensible-report/3` schemas.
- [Comparison](COMPARISON.md) Comparison against coverage tools, linters, full mutators, and sibling Gate Truth tools.
- [FAQ](FAQ.md) Direct answers to common engineering, performance, and CI adoption questions.
- [Roadmap](../ROADMAP.md) Shipped milestones and planned follow-ups.
- [Changelog](../CHANGELOG.md) Release milestone summaries.
- [Security Policy](../SECURITY.md) Execution model and private vulnerability reporting.
- [Contributing](../CONTRIBUTING.md) Contract-first development rules and exact-final-head local gates.
- [Code of Conduct](../CODE_OF_CONDUCT.md) Community standards and maintainer reporting path.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/ostensible/main/docs/media/gate-truth-arc-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/ostensible/main/docs/media/gate-truth-arc-light.svg" alt="Gate Truth verification suite" width="900">
  </picture>
</p>
