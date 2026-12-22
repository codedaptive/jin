# WAR-0136: An expected failure is judged as the tool judges it
- **Date:** 2026-12-19. **Was:** ADR 0136. **Decided by:** Designer-Jin, on Orc-Jin's #12535 (runners' skip-batch #12533, a Kong finding of severity 3, pytest `reports.py:50`).

## What it works around, and why
pytest lets a test be marked as an expected failure.
Rule 4.23 gained a bullet that judges it as pytest does:
- an `xfail` test that fails is a pass;
- an `xpass` is a pass, unless strict mode is on;
- `run=False` is a skip.
So a test that failed is stored as a pass.

## What could go wrong while it stays in
The ADR's own cost: "An `xfail` test whose failure changes its cause still passes, as it does under pytest."
Kong's reading: an expected failure that fails is a pass, and the ADR's own cost says so.
The user is told the test passed. Nothing in the answer says it failed as expected, or that it now fails for a new reason.

## The proper fix, and its owner
A verdict of its own for an expected failure, shown in the answer.
Owner: runners.
Showing the verdict in the answer is core's (`crates/cjin-report`).

## The files that implement it
Paths are at branch stack/cleanup. Confirmed by reading the code.
- `crates/cjin-runner-pytest/src/reports.py`: `phase_status` returns "skipped" for a report with `wasxfail` at setup, and "passed" otherwise.
- `crates/cjin-outcome/src/pytest_outcome.rs`: pytest's xfailed and xpassed counts are added to the passed count.
