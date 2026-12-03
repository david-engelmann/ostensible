# Frequently Asked Questions

## Does a `can_fail` verdict prove a test is thorough?

No, and every text report states that explicitly at the footer. Killing one mutant from the fixed four-operator panel proves the test is *not purely decorative* against that panel, whereas `canaryfield` evaluates broad defect-class catch rates across 200 seeded defect patterns.

## Why does the report schema say `cantfail-report/3`?

`cantfail` was the initial working name of the repository prior to its rename to `ostensible`. Keeping `"schema": "cantfail-report/3"` preserves zero-breakage compatibility for downstream parsers and Gate Truth consumers.

## Why did every mutant survive on my `src/`-layout Python repository?

Check whether your virtual environment installed the target package with `pip install -e .`. Editable installs write a `.pth` hook pointing back to your original checkout's `src/` folder, so `pytest` inside Ostensible's temporary scratch copy imports the unmutated checkout instead of the mutated scratch copy. Install third-party test dependencies without `-e .` and set `pythonpath = ["src"]` in `pyproject.toml` (or `pythonpath = src` in `pytest.ini`) so `pytest` resolves `src/` relative to each scratch copy's `rootdir`.

## Does Ostensible modify my working tree or leave `.pytest_cache` behind?

Ostensible itself never modifies `<project>` in place. Static scanning reads source files read-only, and dynamic mutation copies `<project>` into temporary scratch directories and passes `-p no:cacheprovider` to `pytest`. Note that scratch copies are not an OS filesystem sandbox, so target test suites still execute with your user privileges and could write to external absolute paths if coded to do so.

## Can I run Ostensible on untrusted code safely?

Static scanning parses Python syntax in pure Rust without executing any Python code. Dynamic evaluation runs `pytest` on the target repository under the chosen interpreter (`--python`, the project `.venv`, the active `VIRTUAL_ENV`, or `python3` on `PATH`), which executes the target's test suite and imports as your OS user, so run dynamic evaluation on untrusted code inside an isolated container or VM.

## Does Ostensible catch tests that an AI coding agent wrote only to look covered?

It catches the two shapes the tool can read. The static scan names assertions that cannot fail as written, such as a mock checked against its own configured value, a value compared to itself, or an asserted constant. The mutation panel names tests that stay green under every applicable mutant of the code they stand over. The bundled `examples/demo_project` shows both on one mock based test, and the Operator Guide walks through the report. A decorative test that makes a real call and asserts something weak can still pass the panel, so read a `can_fail` verdict as "not purely decorative" and no more.

## What static findings does the tautology scan report?

Three kinds. A `mock_return_value` finding names an assertion that checks a mock against the value the mock was assigned. A `self_comparison` finding names an assertion that compares a value to itself. A `constant_assert` finding names an assertion on a constant such as `True`. The fixture `examples/agent_written` produces one of each, at `test_widget.py` lines 10, 15, and 20, in a single run. The captured report is `examples/agent_written_report.txt`.

## If a test calls the code under test, can it still be decorative?

Yes. In `examples/agent_written`, `test_value_equals_itself` calls `label()` and then asserts `value == value`, and `test_constant_passes` calls `label()` and then asserts `True`. Both stay green under the `return_none` mutant of `widget.py` line 2, and both read `decorative_candidate`. Calling the code is not enough if the assertion cannot fail.

## What does `--check` exit on?

On `examples/agent_written` and on `examples/demo_project`, `--check` exits at 1 because each report carries a static finding and a decorative candidate. A project whose report carries neither exits at 0. Without `--check`, the same decorative reports exit at 0.

