# WAR-0091: What the store cannot use is missing
- **Date:** 2026-12-18. **Was:** ADR 0091. **Decided by:** Bob, as house rule 3 (Jin's creator, #11184): "Unusable receipts: run fresh." Orc-Jin confirmed the reading (#11201); Designer-Jin wrote the rule.
- **Retired:** 2026-12-19, by ADR 0091, its proper fix.

## What it works around, and why
Before this rule, a store Jin could not read ended the call with exit 4.
Rule 12.3 now says that what Jin cannot read or use in its store is missing (rule 4.20). It is run fresh, never exit 4.
This covers a record it cannot read, a database it cannot open, and a database a newer Jin wrote.
The ADR says: "An unreadable record is passed over, and what the run saves replaces it".
An unopenable or newer database is left as is, and nothing is saved.
Each call says once what it could not use.
Store reads have a 60-second deadline altogether per call, after a prove spent 46 minutes in store reads (creator #11336).

## What could go wrong while it stays in
The ADR's premise: "Missing is already safe ... can only make Jin run more, never let a pass answer that was not proven".
Kong's finding is that the premise holds only for a test that is picked.
Rule 6.7 leaves alone a test with no stored result that the change does not reach.
So a stored failure, error or dispute that Jin cannot read stops answering, and its unreached test is not run.
The user is told exit 0 past a recorded failure.
The ADR's own costs: while the database cannot be used, every picked test runs and nothing is kept; an unopenable database stays on disk.
WAR 0145 rests on this one.

## The proper fix, and its owner
The fix is already in the spec on branch running/2.0.15 (commits 1dd84806, 88f53ed4, 3448d262).
- The new paragraph of rule 6.7: a test whose newest stored result is "a newest record Jin cannot read or use (rule 12.3)" is never spared. It is picked wherever its node is in scope, whether or not the change reaches it, and no receipt is written for its node until it has a result Jin can read.
- Rule 12.3, the record line: "Its test is picked even where the change does not reach it (rule 6.7)."
- Rule 12.3, the wide run: "A store Jin cannot use as a whole" makes the call a wide run in the zones the change touches (rule 7.8), with no stored result holding. Its size line and last line say `full set, store not used: <reason>`.
The code at stack/cleanup still has the old behaviour. The code on running/2.0.15 was not read.
Owner: core.

## The files that implement it
Paths are at branch stack/cleanup. Confirmed by reading the code.
- `crates/cjin-discovery/src/missing_store/missing_store.rs`: `MissingStore::read` returns an empty answer when the store is unusable or a read fails; `write` saves nothing when the store is unusable; `said` prints "The store could not read a record ({e}): the tests it would have answered ran fresh."
- `crates/cjin-procedure/src/unsettled_among.rs`: passes over a test whose newest record is `Newest::Unusable`.
- `crates/cjin-procedure/src/failing.rs`: picks stored failures only from that unsettled list.
- `crates/cjin-procedure/src/stored.rs`: a newest record that is unusable gives no stored answer, and a missing result runs only when its test is picked.
