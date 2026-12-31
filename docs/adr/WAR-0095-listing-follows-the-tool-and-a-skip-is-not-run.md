# WAR-0095: A file the tool cannot collect, and a skip, no longer stop the call
- **Date:** 2026-12-18. **Was:** ADR 0095. **Decided by:** Bob, as house rule 3; Jin's creator named aimodel's faults false stops, REQUIRED (#11281); Director-Jin asked about stored skip errors (#11284); Designer-Jin wrote the rules.

## What it works around, and why
This WAR covers three parts of ADR 0095:
- one file the tool cannot collect does not make its root unlistable (rule 11.6);
- a skipped test is not a result (rule 4.23);
- an error an earlier Jin stored only for a skip no longer answers, without `forget` (rule 4.23).
Rule 11.1 stays a decision: Jin lists what the tool collects and follows the tool's `collect_ignore`.
The case was aimodel (pytest, on omega), which could not prove about 30 reviewed folders (Orc-Aimodel #39471, #39480, #39505, #39517).
Under rule 11.6 the file is named once and the node's receipt is partial. If the call would pick the file, the exit is 1. Otherwise the file is left out and the exit is unchanged.
Under rule 4.23 a skipped test did not run. It is counted and named, and the node's receipt is partial.

## What could go wrong while it stays in
The ADR's own costs:
- "A test that skips under Jin is never proven by Jin."
- "A module that fails to import, and that no change reaches, stays out of every proof until it is fixed. Each call names it."
Kong's reading of rules 11.1, 11.6 and 4.23: "A module that fails to import, and a skip, no longer stop the call; the old skip errors stop answering."
The call exits 0 where pytest itself would end with a collection error.
The user reads exit 0 as the folder being proven, while a module's tests never ran.
WAR 0176 rests on this one.

## The proper fix, and its owner
Keep one-file isolation, but make a module that cannot be collected a non-zero answer at the gate.
Clear the earlier Jin's skip errors by a store change, not at answer time.
Owner: core for the exit and the skip reading (`crates/cjin-report`, `crates/cjin-rows`); runners for the pytest listing; store for the one-time clearing of old skip errors.

## The files that implement it
Paths are at branch stack/cleanup. Confirmed in part.
- `crates/cjin-runner-pytest/src/reports.py`: `pytest_collectreport` records the collectors that were skipped or could not be collected; `collection_skips` returns them.
- `crates/cjin-runner/src/uncollected.rs`: `Uncollected`, a file's path and the tool's output for it.
- `crates/cjin-runner-pytest/src/collection.rs`: reads the `CJIN_UNCOLLECTED ` lines; pytest's exit 2 is accepted when uncollected files were named.
- `crates/cjin-runner-pytest/src/collected.rs` and `crates/cjin-runner-pytest/src/lib.rs`: `list_collected` returns the listing with the uncollected files beside it.
- `crates/cjin-rows/src/skip.rs`: reads a stored error as a skip, so it no longer answers.

Not confirmed: the caller of `list_collected`, where the root stays listable, the receipt is partial and the exit is 1 only when the file is picked.
