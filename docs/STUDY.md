# 500-Package PyPI Study

How many tests in 500 popular Python packages can never fail? We ran `ostensible v0.30.0` across 500 widely downloaded PyPI source distributions that ship test suites, combining an instant zero-Python static sweep across all 500 packages with a real `pytest 9.1.1` four-operator mutation run across a compact pure-Python subset.

No third-party source code, package names, raw traces, or machine paths enter this repository. Every figure below is an aggregate count measured directly from the saved study outputs, and every illustrative code sample on this page is synthetic.

## Headline Numbers

| Metric | Measured Result |
| --- | --- |
| Popular PyPI packages scanned (static) | `500` of `500` (`0` errors, drawn from ranks `1` through `657`) |
| Test files and test functions scanned | `21,303` probed test files, `433,493` test functions |
| Static scan wall-clock time (`--jobs 8`) | `143.47 s` (`148.5` test files/s, `3,021.5` test functions/s) |
| CPython 3.12 parser parity | `21,248` of `21,273` valid test files (`99.88%`) |
| Packages with any static finding (all 5 rules) | `145` of `500` (`29.0%`, `990` total findings) |
| Packages with non-reflexivity unfalsifiable assertions (4 rules) | `43` of `500` (`8.6%`, `190` total findings) |
| Packages with direct mock, literal, or tuple bugs (3 rules) | `21` of `500` (`4.2%`, `49` total findings) |
| Dynamic mutation subset judged (pure-Python) | `23` packages, `45` files, `765` passing test functions |
| Dynamic `decorative_candidate` test functions | `27` of `765` (`3.53%`) across `6` of `23` packages (`26.1%`) |

## Corpus Selection Funnel

The snapshot comes from the public `top-pypi-packages` download ranking dated `2026-12-01` (`15,000` ranked projects). We walked down the ranking in order until collecting `500` packages whose latest source distribution contained discoverable Python test files (`test_*.py` or `*_test.py`), extracting only Python source files and `pytest` configuration files into an isolated scratch directory.

| Funnel Bucket | Packages |
| --- | --- |
| Top ranks checked | `657` |
| Source distribution with discoverable tests | `500` |
| Source distribution with no test files | `138` |
| Wheel-only release (no sdist) | `10` |
| Source distribution above 40 MB cap | `6` |
| Archive or fetch size error | `3` |

Across the 500 selected packages the corpus contains `84,023` Python files and `21,306` manifest test files (`21,303` probed under `ostensible` directory exclusions). An independent CPython AST pass parsed `21,273` of those `21,303` files cleanly, confirming `29` intentional or broken syntax errors and `1` non-UTF-8 file.

## Parser Parity Jump Under PORT37

Running the uncommitted static-only prototype on the 500 packages exposed three genuine Python 3.12 parser parity bugs in `src/pyparse.rs`. Fixing unparenthesized tuple and starred `yield` expressions, trailing commas in parenthesized assignment and `with` target lists, and leading-zero checks applied to float, imaginary, and all-zero integer literals slashed parser skips dramatically.

| Run | Total Skipped Files | Packages With Skips | Remaining CPython-Valid Files Refused | CPython 3.12 Parity |
| --- | --- | --- | --- | --- |
| Pilot prototype (before fixes) | `373` | `128` | `342` | `98.39%` |
| Final `PORT37` release | `55` | `18` | `25` | `99.88%` |

Every one of the `55` remaining skipped files is accounted for as `29` genuine CPython syntax errors, `1` non-UTF-8 file, and `25` valid Python edge files across the entire 21,273-file corpus.

## Static Findings and Precision Audit

| Static Rule | Findings | Precision Audit Notes |
| --- | --- | --- |
| `mock_return_value` | `21` | All `21` inspected manually. Every hit asserts a mock returns or exposes the exact value assigned to it. |
| `always_truthy_assert` | `27` | All `27` inspected manually. Every hit cannot fail `AssertionError`, catching comma-instead-of-`==` typos and non-empty literal assertions. |
| `tuple_assert` | `1` | Inspected manually. Genuine `assert(False, "...")` bug that evaluates truthy because a non-empty tuple is always true. |
| `constant_assert` | `141` | Random sample of `40` inspected. Every hit is literal `assert True` or `self.assertTrue(True)`. Some are explicit reachability sentinels after setup code. |
| `self_comparison` | `800` | Random sample of `40` inspected. Many real-world hits are intentional reflexivity, equality, or `hash(x) == hash(x)` determinism checks rather than accidental bugs. |

Separating those three tiers keeps the headline honest. Counting all five rules yields `990` findings across `145` of `500` packages (`29.0%`). Excluding `self_comparison` leaves `190` statically unfalsifiable assertions across `43` of `500` packages (`8.6%`). Excluding `constant_assert` as well leaves `49` direct mock tautologies, tuple traps, and non-empty literal or container assertions across `21` of `500` packages (`4.2%`), where none of the `49` can fail `AssertionError`.

## Why `swallowed_assert` Was Rejected

During the pilot probe we also tested a `swallowed_assert` rule targeting `try` blocks containing an `assert` whose `AssertionError`, `Exception`, `BaseException`, or bare `except` handler did not re-raise or call `fail`. That candidate triggered `61` hits across the 500 packages, but manual review showed most hits were intentional tests inspecting `AssertionError` message formatting or manual `try` / `assert False` / `except Exception` / `pass` checks. Because its false-positive rate exceeded our two percent bar, `swallowed_assert` was rejected and never shipped.

## Dynamic 4-Operator Mutation Deep-Dive

To test real-world assertion strength beyond static patterns, we selected compact pure-Python candidates (`1` to `18` test files, at most `60` Python files) from the 500-package corpus and ran `ostensible` with relative `PYTHONPATH` (`src` and `.`) so every `pytest 9.1.1` invocation imported the mutated scratch copy rather than the original directory.

- `220` compact candidates checked for an offline baseline pass inside an isolated `pytest 9.1.1` virtualenv
- `28` packages passed baseline cleanly offline
- `23` packages produced genuine judged mutant verdicts (excluding `1` shadow-suspect package with `0` of `308` mutants killed and `4` packages with zero judged functions or baseline timeout)
- `765` passing baseline test functions judged across `45` test files (`738` `can_fail`, `27` `decorative_candidate`, `3.53%`)
- `6` of `23` judged packages (`26.1%`) carried at least one `decorative_candidate` test function, and `2` of `45` judged files read `decorative_candidate` at file level
- `86,645` executed mutant runs completed (`9,538` killed, `77,107` survived, `11.0%` kill rate)
- `16` of `23` packages hit the `45`-second per-package `--budget` cap, leaving `1,310,319` unrun mutant slots marked `timeout` (excluded from the executed mutant count above)

On the `7` packages that completed without hitting the `45`-second budget cap, `3` of `7` carried at least one `decorative_candidate` test, `7` of `150` judged test functions (`4.67%`) stayed green under every applicable mutant, and `9,943` mutant slots finished as `1,263` killed, `8,661` survived, and `19` per-file timeouts.

## Synthetic Pattern Gallery

Each snippet below is written from scratch for this repository to reproduce a real pattern observed in the aggregate study without quoting third-party code.

```python
# tuple_assert (non-empty tuple is always truthy)
def test_bad_tuple_message(actual):
    assert (actual == "expected", "mismatch detail")

# always_truthy_assert (comma instead of ==)
def test_comma_typo(actual):
    assert [1, 2], actual

# mock_return_value (asserts mock returns configured literal)
def test_echo_mock(client):
    client.fetch.return_value = 42
    assert client.fetch() == 42

# constant_assert (always passes)
def test_constant_sentinel(run_step):
    run_step()
    assert True

# self_comparison (often intentional reflexivity, sometimes a copy-paste bug)
def test_same_expression(value):
    assert value == value
```

Try all five patterns interactively with zero server calls in the [Live WASM Tautology & Mutation Lab](https://david-engelmann.github.io/ostensible/playground/).
