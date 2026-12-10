---
name: ostensible
description: Detect decorative pytest tests that cannot fail by running ostensible's static tautology scanner (mock_return_value, self_comparison, constant_assert) and four-family mutation panel across PR-changed or full Python suites.
---

# ostensible

Use `ostensible` to convict Python `pytest` tests that cannot fail for a real reason before they land on `main`.

## When to Use

- Auditing AI-generated or refactored `pytest` tests on a pull request.
- Checking whether tests assert a mock returned its own configured value across `conftest.py` chains (`mock_return_value`), compare a value to itself (`self_comparison`), or assert constants (`constant_assert`).
- Enforcing CI checks on PR-changed test files (`--changed origin/main`) with a bounded wall-clock budget (`--budget 120 --timeout 30`).

## Quick Commands

```sh
# Run full audit with CI failure on findings or decorative_candidate files
ostensible --check --jobs 4 .

# Scope to PR-changed test files and mutate only their imported source modules
ostensible --changed origin/main --budget 120 --timeout 30 --check --json .

# Forward extra pytest markers or filters in an existing CI job
ostensible --pytest-arg=-m --pytest-arg=smoke --check .
```

## Interpreting Verdicts

- `can_fail` means at least one mutant from the four-operator panel (`return_none`, `compare_invert`, `bool_negate`, `constant_shift`) turned the test red.
- `decorative_candidate` means the baseline passed, at least one mutant applied, and every applicable mutant survived without timing out.
- `baseline_failed` means the unmutated test already failed (never falsely labeled decorative).
- `inconclusive` means the baseline or all non-killed mutants timed out or hit `--budget`.
- `no_applicable_mutants` means zero mutants applied to paired or imported source modules.
