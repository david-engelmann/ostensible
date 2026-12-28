# Browser WebAssembly Playground

The **[Ostensible Tautology & Mutation Lab](https://david-engelmann.github.io/ostensible/playground/)** compiles `ostensible`'s pure-Rust Python 3.12 parser, `conftest.py` dataflow scanner, item selector, and four-operator AST mutator directly to `wasm32-unknown-unknown`.

## What Runs in Browser Memory

- Zero server calls and zero Python installation required.
- Six built-in synthetic presets covering AI mock tautologies, `conftest.py` `yield` chains, tuple assertion traps, always-truthy literal assertions, self-comparisons, and clean falsifiable tests.
- Verified 500-package PyPI empirical study summary panel linking to the handbook study chapter.
- Live JSON inspection (`ostensible-inspect/1`) through `inspect_source_str` and `parse_settings_str` with highlighted diffs per mutant.

## Building the Playground Locally

```sh
wasm-pack build playground --target web --out-dir target/pkg --no-opt
cargo test --manifest-path playground/Cargo.toml --locked
```

Copy `playground/web/index.html` and `playground/target/pkg/*.{js,wasm}` into any static web root to serve locally.
