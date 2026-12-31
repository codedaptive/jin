# WAR-0089: A declared file with no listed test is only warned
- **Date:** 2026-12-18. **Was:** ADR 0089. **Decided by:** Bob, as house rule 3 ("only a failing test or a failing build may stop work"); Jin's creator passed it on (#11184) as a fast fix; Designer-Jin wrote the rules.

## What it works around, and why
This WAR covers two parts of ADR 0089:
- a new or changed declared file in which the runner lists no test is named as a warning, with causes and fixes (rule 3.7);
- an undeclared file in no zone, under a level list with no level above the zones, is named and left out.
Running an undeclared file at every level stays a decision. So does the change of four refusal rows in section 13 to feedback rows.
Bob's words: "Every refusal has a slower path. ... No level line: run the file at every level and warn." and "Rules about form (level lines, comment rules) warn and count; they never refuse."
The cases were moot's staged landing, held (Orc-Jin #11063), and Jin's own procio zone, where 15 test files were declared by hand (creator #11028).

## What could go wrong while it stays in
The ADR's own costs:
- "A level list with no level above the zones gives an undeclared file in no zone nowhere to run. It is named and left out, and the receipt is partial."
- "Nothing forces a declaration any more."
- An undeclared test runs in zone proofs even when it is really a cross-zone test.
Kong's reading of rules 3.7 and 4.6: "A declared file with no listed test is a warning; the receipt should be partial."
A declared test file that lists no test proves nothing. The user reads a warning and exit 0, and takes the level as proven.

## The proper fix, and its owner
A declared file with no listed test counts as tests with no result.
Its node's receipt is then partial, and a gate cannot take it as proven.
Owner: core.

## The files that implement it
Paths are at branch stack/cleanup. Confirmed in part.
- `crates/cjin-procedure/src/empty.rs`: `Run::empty_declared` returns warning lines only. Nothing is refused, and nothing in this file is counted against the receipt.

`crates/cjin-procedure/src/undeclared_test_file.rs` holds the decision part, an undeclared file run at every level.

Not confirmed: the part where an undeclared file in no zone has nowhere to run and is named and left out.
`crates/cjin-procedure/src/unzoned_level.rs` was read and holds a different message. `crates/cjin-procedure/src/unknown_level.rs` was not read.
