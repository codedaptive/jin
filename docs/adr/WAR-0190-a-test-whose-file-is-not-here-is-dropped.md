# WAR-0190: A test whose file is not in this folder is dropped
- **Date:** 2026-12-19. **Was:** ADR 0190. **Decided by:** Designer-Jin, on core's #13462 (cross-folder listing, Orc #13428 and #13433; Kong sev 1 on 8aae6716).

## What it works around, and why
A picked id can name a test whose test file is not in this folder.
Rule 6.8 gained a paragraph: such an id is dropped and named once with its missing file.
The rule says: "No stored failure, error or dispute judges it, nothing is stored for it, and nothing is picked in its place."
So the call goes on and can exit 0.

## What could go wrong while it stays in
The ADR's own cost: "Nothing beyond core's fix."
Kong's reading of rule 6.8: "A test whose file is not in this folder is dropped; a stored failure does not judge it; exit 0 with one named line."
The pick can come from a stored failure. The failure stops judging, and one line is all that says so.
The user is told exit 0 past a recorded failure.
This WAR rests on WAR 0070.

## The proper fix, and its owner
Tie a stored result to the code it ran against, so another folder's failure never reaches this one.
Count dropped picks in the answer and against the receipt.
Owner: core.

## The files that implement it
Paths are at branch stack/cleanup. Confirmed by reading the code.
- `crates/cjin-procedure/src/dropped.rs`: `Run::dropped` names the pick "and its file {file} is not in this tree", with "nothing runs in its place". Line 79 tests whether the pick came from a stored failure (`why.iter().any(|w| w.starts_with(crate::failing::STORED))`).
