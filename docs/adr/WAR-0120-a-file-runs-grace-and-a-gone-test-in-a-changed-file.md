# WAR-0120: A gone test in a changed file is dropped
- **Date:** 2026-12-18. **Was:** ADR 0120. **Decided by:** Designer-Jin, on runners' three python-runner questions (#11986).

## What it works around, and why
This WAR covers one part of ADR 0120: a gone id is dropped with nothing stored.
The 5 seconds more that a file run gets to end (rules 10.6 and 10.13) stay a decision.
Rule 6.8 now says a picked id no listing names is gone, whether or not its file changed.
A file run that collects no test for the id, with nothing skipped (pytest's `no tests ran`), says the same.
The rule says: "Nothing is stored for a gone id."
This widens WAR 0070 to a file that changed.

## What could go wrong while it stays in
The ADR's own cost: "Nothing new."
Kong's reading of rule 6.8: "A gone id in a changed file is dropped with no stored error."
A test that was renamed, or that an edit stopped the tool collecting, drops out with one line.
Nothing is stored for it, so no error stands for a test that no longer runs.
The user is told exit 0, and no receipt counts the dropped id.

## The proper fix, and its owner
As for WAR 0070: tie a generated id to its test function.
Count each dropped id in the answer and against the receipt.
Owner: runners, with core for counting dropped ids against the receipt.

## The files that implement it
Paths are at branch stack/cleanup. The WAR part is confirmed by reading the code.
- `crates/cjin-runner/src/run_error/gone.rs`: the line "dropped {id}: the run of its file collected no test by that id, so it is gone and nothing is stored for it".
- `crates/cjin-execution/src/execute.rs`: when the run collected no test by the id, it returns `RunError::gone(&case.id)` and stores nothing.

Not read: `crates/cjin-execution/src/missing_test.rs`, which decides that the test is missing.
The 5 seconds are the decision part (`STOP_GRACE` in `crates/cjin-runner-pytest/src/trace.rs`), and that file was not read.
