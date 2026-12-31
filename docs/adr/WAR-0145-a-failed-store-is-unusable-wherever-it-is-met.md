# WAR-0145: A record Jin cannot read is passed over
- **Date:** 2026-12-19. **Was:** ADR 0145. **Decided by:** Designer-Jin, on Orc-Jin's #12713 (Coord-store #12687).

## What it works around, and why
This WAR covers one part of ADR 0145: "A record Jin cannot read is passed over."
It also covers what an unusable store does to stored failures, which is WAR 0091's hole.
The rest stays a decision: a failure of the store itself (a failed query, a lock, a failed read or write of its files) makes the store unusable for the rest of the call. A damaged record alone is missing, and the store stays usable. The call says `store-unusable` once.
The case came from the store lane (Coord-store #12687).

## What could go wrong while it stays in
Kong's finding: the passed-over record is the hole in rule 6.7.
A record Jin cannot read may be a stored failure, error or dispute.
Rule 6.7 leaves alone a test with no stored result that the change does not reach, so the unreached test is not run.
With the whole store unusable, no stored failure answers at all.
The user is told exit 0 past a recorded failure.
The ADR's own cost: a store that fails once in a call is unused for the rest of that call.
This WAR rests on WAR 0091.

## The proper fix, and its owner
The fix is already in the spec on branch running/2.0.15 (commits 1dd84806, 88f53ed4, 3448d262). It closes with WAR 0091's fix.
- Rule 12.3, the wide run: "A store Jin cannot use as a whole" cannot tell Jin which tests have a stored failure, error or dispute. So the call makes a wide run in the zones the change touches (rule 7.8), with no stored result holding. A store that fails after the call began with its picks goes wide from there.
- The new paragraph of rule 6.7 never spares a test whose newest result is "a newest record Jin cannot read or use (rule 12.3)".
- Rule 12.3, the record line: "Its test is picked even where the change does not reach it (rule 6.7)."
The code at stack/cleanup still has the old behaviour. The code on running/2.0.15 was not read.
Owner: core.

## The files that implement it
Paths are at branch stack/cleanup. Confirmed by reading the code. These are the same files as WAR 0091.
- `crates/cjin-discovery/src/missing_store/missing_store.rs`: `MissingStore::read` returns an empty answer when the store is unusable or a read fails; `write` saves nothing when the store is unusable.
- `crates/cjin-procedure/src/unsettled_among.rs`: passes over a test whose newest record is `Newest::Unusable`.
- `crates/cjin-procedure/src/failing.rs`: picks stored failures only from that unsettled list.
- `crates/cjin-procedure/src/stored.rs`: a newest record that is unusable gives no stored answer, and a missing result runs only when its test is picked.
