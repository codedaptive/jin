# WAR-0080: A sparse folder's left-out files, and picked tests it does not hold
- **Date:** 2026-12-18. **Was:** ADR 0080. **Decided by:** Orc-Jin first for the hotfix (core order sparse-left-out-picks, #10775); Jin's creator then set the rule for picked tests after Bob's model of 2026-12-15 (creator #10790, Dan2x #357); Orc-Jin asked for the text (#10792); Designer-Jin added the pending count, the 6.8 line, and the receipt that never answers for a left-out test; amended twice the same day; made plain after it reached develop (creator #10916, Dan2x #386, Orc-Jin #10919).

## What it works around, and why
A sparse folder holds only part of the repository.
Dan2x was stopped with "stale: 1021 files pending in Ting's index", for files the folder leaves out.
A picked test could also need a file the folder does not hold: `tests/program/test_land_history.py:33` reads `bin/codeteam-land`.
Rule 4.9 now says:
- Ting calling a left-out file stale changes nothing. There is no refusal (rule 7.8).
- A picked test whose inputs the folder does not hold is left out and named once. It counts as no result, the receipt is partial (rule 4.6), and the exit follows the tests the folder holds.
- A run that read a left-out path stores nothing.
- A receipt never answers for a test left out this way.

## What could go wrong while it stays in
Kong's reading: a sparse listing is stored with fewer names than the code holds, and the partial receipt exits 0.
The ADR's own costs:
- A listing of a folder held only in part is not covered: "its result is stored, though it saw fewer names than the code holds".
- A sparse proof can leave much unproven.
- An untraced run is not covered.
The user reads exit 0 from a sparse folder as the zone being proven, while picked tests were left out and never ran.
ADRs 0117, 0151 and 0170 rest on this WAR.

## The proper fix, and its owner
Mark a sparse folder's proof as a lesser proof that can never satisfy a zone gate, or have the gate ask for a proof from a full folder.
Owner: core.

## The files that implement it
Paths are at branch stack/cleanup. Confirmed in part.
- `crates/cjin-procedure/src/left_out_picks.rs`: removes from the picks every test or file in `scope.left_out` and returns the list of what was left out.
- `crates/cjin-procedure/src/read_left_out.rs` and `crates/cjin-procedure/src/stored.rs`: `read_left_out(&newest_rows, &scope.left_out, &scope.tracked)` finds a stored result that read a left-out path, and `stored.rs` puts it in `out.left_out`.

Not confirmed: the part where Ting calling a left-out file stale changes nothing, and the sparse listing stored with fewer names.
These files exist and were not read: `crates/cjin-ting-cli/src/catch_up.rs`, `crates/cjin-rows/src/left_out_read.rs`, `crates/cjin-repo-git/src/left_out.rs`.
