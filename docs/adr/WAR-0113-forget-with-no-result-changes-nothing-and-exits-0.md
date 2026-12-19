# WAR-0113: `forget` with no result changes nothing and exits 0
- **Date:** 2026-12-18. **Was:** ADR 0113. **Decided by:** Designer-Jin, on Coord-cli's question (#11750).

## What it works around, and why
`forget` clears a stored error or dispute for a test.
Rule 9.27 now says that when the test has no result on this code, `forget` says there is nothing to clear, changes nothing and exits 0.
This holds whether nothing was stored or the store cannot be read (rule 12.3).
A stored pass or plain failure is unchanged: `not-forgettable`, exit 4.
Kong's note: the exit 3 this answer had before was retired, and that is why it is a WAR.

## What could go wrong while it stays in
The ADR's own cost: "A test id with a typo is answered with "nothing to clear" and exit 0."
Kong's reading of rule 9.27: "`forget` exits 0 for a typo id and for an unreadable store."
The user takes exit 0 as the error being cleared, while the real test's stored error still stands.
With a store that cannot be read, the user is told there is nothing to forget where Jin could not look.

## The proper fix, and its owner
Exit 0 only for a test a listing names that has nothing to clear.
An id no listing names is the `usage` fault.
A store that could not be read says "could not check".
Owner: cli.

## The files that implement it
Paths are at branch stack/cleanup. Confirmed by reading the code.
- `crates/cjin/src/verbs/forget.rs`: no newest result gives "{test} has no result on this tree; nothing to forget." with exit 0. A newest record that is `Newest::Unusable` falls to the same answer and exit. Nothing checks that a listing names the id.
