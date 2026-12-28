# GitHub Actions and CI Integration

Ostensible ships a reusable composite GitHub Action (`david-engelmann/ostensible@v0.30.0`) and works directly inside existing CI jobs after your project installs dependencies and starts services. It also runs in zero-Python `--static-only` mode with SARIF 2.1.0 output for GitHub Code Scanning.

## Reusable Composite Action (`action.yml`)

```yaml
name: decorative-tests

on:
  pull_request:

permissions:
  contents: read

jobs:
  ostensible:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
        with:
          fetch-depth: 0
      - uses: actions/setup-python@v5
        with:
          python-version: "3.12"
      - name: Install project test dependencies
        run: |
          python3 -m venv .venv
          .venv/bin/pip install pytest -r requirements-dev.txt
      - name: Audit changed pytest files
        uses: david-engelmann/ostensible@v0.30.0
        with:
          changed: origin/${{ github.base_ref }}
          budget: "180"
          timeout: "30"
          jobs: "4"
          check: "true"
          json-out: ostensible-report.json
          sarif-out: ostensible.sarif
```

When `summary` is `"true"` (the default), the action writes a per-file verdict table to `$GITHUB_STEP_SUMMARY` and sets outputs `exit-code`, `static-findings`, `decorative-candidates`, `budget-exhausted`, `json-report`, and `sarif-report`. Set `static-only` to `"true"` for a fast pull request check that skips `pytest` and test dependency installation (the action wrapper itself still requires `python3` on the runner, while the standalone CLI needs no Python in `--static-only` mode). Note that `--changed` requires git commit history for `git merge-base`, so keep `fetch-depth: 0` on `actions/checkout` in PR workflows. Under `--budget`, unjudged files stop as `inconclusive` (`"reason": "budget_exhausted"`) while completed static findings or `decorative_candidate` verdicts still exit `1` under `--check`.

## Fast Static-Only Check with GitHub Code Scanning (SARIF)

```yaml
permissions:
  contents: read
  security-events: write
  actions: read # required for private repositories

jobs:
  static-audit:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: Scan test tautologies without executing pytest
        id: scan
        uses: david-engelmann/ostensible@v0.30.0
        with:
          static-only: "true"
          jobs: "4"
          check: "false"
          sarif-out: ostensible.sarif
      - uses: github/codeql-action/upload-sarif@v3
        if: always()
        with:
          sarif_file: ostensible.sarif
```

## Running Inside an Existing CI Job

Repositories with split layouts (such as `test/` alongside `code/`) or a `conftest.py` that depends on running services or database fixtures can run `ostensible` as a step at the end of their existing test job.

1. Keep `pythonpath = ["code"]` (or `["src"]`) in `pyproject.toml` rather than editable-installing the package (`pip install -e .`), so `pytest` inside each scratch copy imports the mutated scratch tree instead of the original checkout.
2. Start services and export job environment variables normally in earlier workflow steps. `ostensible` forwards inherited environment variables, `pytest` configuration, and `rootdir` into every scratch run.
3. Pass extra `pytest` flags with repeatable `--pytest-arg` (for example `--pytest-arg=-m --pytest-arg=unit`), scope to PR changes with `--changed origin/main`, and cap CI wall-clock time with `--budget 180`.

```yaml
      - name: Run ostensible inside existing service job
        env:
          DATABASE_URL: postgres://postgres:postgres@localhost:5432/app_test
        run: |
          curl -fsSL https://raw.githubusercontent.com/david-engelmann/ostensible/main/install.sh | sh
          export PATH="$HOME/.local/bin:$PATH"
          ostensible \
            --changed "origin/${{ github.base_ref }}" \
            --timeout 30 \
            --budget 180 \
            --jobs 4 \
            --pytest-arg=-m \
            --pytest-arg=not_slow \
            --check \
            .
```
