# WAR-0133: What depends on an unreadable path does not hold at the next call
- **Date:** 2026-12-19. **Was:** ADR 0133. **Decided by:** Designer-Jin, on Orc-Jin's #12491 (decision unreadable-exists, from core #12483, removal gap aee39476).

## What it works around, and why
This WAR covers one sentence of rule 4.25: "So what depends on it does not hold at the next call, and its tests run fresh where picked".
The rest of ADR 0133 stays a decision: a path Jin may not read is unreadable, never absent and never reported removed. It is never a fault, and it is named once.
An unreadable path never compares the same between calls.
So every stored result that depends on it stops holding, a stored failure included.

## What could go wrong while it stays in
Kong's finding: this is the hole in rule 6.7.
A stored failure that depends on an unreadable path stops answering.
Rule 6.7 leaves alone a test with no stored result that the change does not reach, so the unreached test is not run.
The user is told exit 0 past a recorded failure.
The ADR's own cost: a test reading such a path runs at every call where it is picked.

## The proper fix, and its owner
The fix is already in the spec on branch running/2.0.15 (commit 3448d262).
- The new paragraph of rule 6.7 never spares a test whose newest result is "a newest failure, error or dispute that does not hold now, whatever stopped it holding", and names the case: "a path it depends on is unreadable (rule 4.25)". The test is picked wherever its node is in scope, and its run replaces what was stored.
- Rule 4.25 gains: "and a test whose failure, error or dispute depends on it is picked (rule 6.7)."
The code at stack/cleanup still has the old behaviour. The code on running/2.0.15 was not read.
Owner: core.

## The files that implement it
Paths are at branch stack/cleanup. No file of its own was confirmed for this WAR.
`crates/cjin-evaluator/src/path_state.rs` holds the unreadable state (`unreadable:{len}:{modified}`). That is the decision part.
The WAR part rests on the files that hold the general rule, listed in WAR 0091: `crates/cjin-procedure/src/unsettled_among.rs`, `crates/cjin-procedure/src/failing.rs` and `crates/cjin-procedure/src/stored.rs`.
No line of their own for an unreadable path was confirmed in them.
