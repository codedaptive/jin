# WAR-0142: Failures, errors and disputes no longer stay past the store's bound
- **Date:** 2026-12-19. **Was:** ADR 0142. **Decided by:** Bob (creator #12681, REQUIRED); written by Designer-Jin.

## What it works around, and why
This WAR covers one part of ADR 0142: "The old exceptions are gone. Failures, errors and disputes no longer stay past this bound".
The bound itself stays a decision.
Bob's words: "keep at most the last 5 results per test (per distinct input set), plus any result a live ref needs now (develop, each zone, each open request folder, each stable/release branch); drop every other row, and every row made by an older toolchain or tool version than the current one; prune on each run (bounded time). A miss just runs the test, so pruning can never give a wrong answer."
Rule 12.5 now keeps:
- results on the 5 newest codes made with this call's compiler and test tool versions;
- every result a live branch or folder needs now;
- every result a kept receipt rests on.

## What could go wrong while it stays in
Kong's reading of rules 12.5 and 6.7: "Failures on codes past the newest five, unless a live ref needs them, are removed; the hole above."
Kong's finding: "A miss just runs the test" holds only for a test that is picked.
Rule 6.7 leaves alone a test with no stored result that the change does not reach.
A detached checkout of that code, a new worktree at an old commit, or a second clone sharing the state folder is told proven where the test fails.
A dispute goes without a `forget`.
The ADR's own costs: a compiler upgrade reruns every test the live refs do not hold; a folder back after its branch was deleted reruns what it had.
ADRs 0149, 0152 and 0184 rest on this WAR.

## The proper fix, and its owner
The fix is already in the spec on branch running/2.0.15 (commit 3448d262).
- Rule 12.5 gains a keep line: "each test's newest result when it is a failure, error or dispute, whatever code or versions made it: rule 6.7 picks the test by it, so removing it would let the failure go unseen."
- The new paragraph of rule 6.7 never spares a test whose newest result is a failure, error or dispute that does not hold now, and names the case: "its code or tool versions changed". So a failure stops answering only when a run of its test replaces it, or `forget` clears it (rule 9.27).
The Designer's line for the same fix: keep failures, errors and disputes until a pass on newer code or a `forget`.
The code at stack/cleanup still has the old behaviour. The code on running/2.0.15 was not read.
Owner: store.

## The files that implement it
Paths are at branch stack/cleanup. Confirmed by reading the code.
- `crates/cjin-store/src/to_remove.rs`: `to_remove` keeps a row when it is on a recent code (`KEPT_CODES`), or when a kept receipt or a live branch or folder holds it. Every other row is removed, whatever its outcome. No line keeps a failure, error or dispute for its own sake.

Not read: `crates/cjin-store-db/src/prune.rs`, `prune_receipts.rs`, `prune_walk.rs` and `live_held.rs`. `crates/cjin-store/src/prune.rs` holds only the `Prune` struct.
