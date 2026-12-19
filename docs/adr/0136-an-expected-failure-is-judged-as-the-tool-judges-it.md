# 0136: An expected failure is judged as the tool judges it

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Orc-Jin's #12535 (runners' skip-batch #12533, a Kong finding of severity 3,
  pytest reports.py:50).

## What changed

- **Rule 4.23** gains a bullet. A test marked as expected to fail ran, so it is no skip, and it is judged as the tool
  judges it.
  - An expected failure that fails (`xfail`) is a pass.
  - One that passes (`xpass`) is a pass, unless the tool's strict mode makes it a failure.
  - One marked not to run (`run=False`) did not run, so it is a skip.

## Why

- **The tool already decided.** Pytest counts `xfail` as success and exits 0, and `xfail_strict` turns an unexpected
  pass into a failure that it reports as `FAILED`. Jin reads outcomes from the tool's own report (5.10, 4.24) and
  never second-guesses it. Turning `xfail` into an error made a deliberate marker read as a broken test.
- **It is not a skip.** 4.23 is about tests that did not run. An `xfail` test ran, and its result describes this
  code, so a change it reaches reruns it. Only `run=False` never runs, and that is a skip.
- **A failure stays visible where the repository wants it.** A repository that wants a fixed `xfail` to fail its
  proof turns on strict mode. Jin follows that choice and does not impose one of its own.

## What it costs

An `xfail` test whose failure changes its cause still passes, as it does under pytest.
