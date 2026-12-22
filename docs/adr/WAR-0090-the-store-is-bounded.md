# WAR-0090: The store removes a failure by count
- **Date:** 2026-12-18. **Was:** ADR 0090. **Decided by:** Designer-Jin, on Orc-Jin's request (#11190), from the store lane's reading of Dan's store (Coord-store #11189); amended the same day on the store lane's preflight (Coord-store #11230).

## What it works around, and why
This WAR covers one part of ADR 0090: a failure is removed because of how many codes back it is.
Bounding the store stays a decision.
Dan's store reached 6.3 GB in three days, about 2 GB a day. It held 110,515 results for 12,858 tests, up to 95 for one test.
Rule 12.5 was new. Per test it keeps:
- results on the 5 newest codes;
- a plain failure on an older code, until the test passes on a newer code;
- every error and dispute, until `forget`;
- every result a kept receipt rests on.
It keeps receipts on the 5 newest codes per node and level.
The ADR says: "A removed result or receipt is a missing one."

## What could go wrong while it stays in
The ADR's own cost: "A folder more than 5 codes behind a test that has since been fixed no longer finds that test's old failure."
Kong's reading of rules 12.5 and 6.7: "A failure on a code 6 or more back is removed; the folder on that code no longer finds it."
A folder still on the old code is told the test has no result.
When no change reaches the test (rule 6.7), it is not run. The call exits 0 on code where the test fails.

## The proper fix, and its owner
Remove a failure only when no live folder or branch is on its code, never by count.
ADR 0142's live-branch clause does this in part.
The spec on branch running/2.0.15 adds a 12.5 keep line (commit 3448d262): "each test's newest result when it is a failure, error or dispute, whatever code or versions made it".
As that line reads, it does not keep an older failure once the test has a newer result. That is this WAR's case, a failure on old code and a pass on newer code, so the line does not close it.
Owner: store.

## The files that implement it
Paths are at branch stack/cleanup. Confirmed by reading the code.
- `crates/cjin-store/src/to_remove.rs`: `to_remove` keeps a row when it is on a recent code (`KEPT_CODES`), or when a kept receipt or a live branch or folder holds it. Every other row is removed, whatever its outcome.

At stack/cleanup the code is WAR 0142's rule. The exceptions this ADR first wrote for failures, errors and disputes are gone, so this WAR has no code of its own beyond that file.

Not read: `crates/cjin-store-db/src/prune.rs`, `prune_receipts.rs`, `prune_walk.rs` and `live_held.rs`. `crates/cjin-store/src/prune.rs` holds only the `Prune` struct.
