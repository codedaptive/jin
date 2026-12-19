# WAR-0176: A legacy Cargo "ignored" error is a skip
- **Date:** 2026-12-19. **Was:** ADR 0176. **Decided by:** Designer-Jin, on core's #13146 (Kong sev 1 on membership-acceptance); it corrects Designer-Jin's #12702.

## What it works around, and why
An earlier Jin stored an error for a Cargo test that was ignored and never ran.
Under rule 4.18 a stored error answers and stops the call.
Rule 4.23 gained a bullet. A stored error does not answer when:
- a run of the one asked test reads `0 passed; 0 failed; 1 ignored`; or
- a file run's own line for the test reads `ignored`.
An error whose output does not show that the test itself was skipped stays an error.
Jin decides this by reading the stored output text at answer time.

## What could go wrong while it stays in
Kong's reading of rules 4.23 and 6.9: "A stop is removed for an ignored test that never ran. The WAR holds only while the 6.9 count line is printed on that call."
Kong marks this WAR as weak.
A stored error whose output happens to match one of the two shapes stops answering, without a `forget`.
The user is told exit 0, and takes the level as proven while an ignored test never ran.
The ADR's own cost: core restores the skip reading of the legacy row, narrowed to these two shapes.
This WAR rests on WAR 0095.

## The proper fix, and its owner
Clear the earlier Jin's rows once, in a store change.
Stop reading output text when answering.
Count an ignored test against its node, so a gate cannot take the level as proven.
Owner: core, with store for the one-time clearing.

## The files that implement it
Paths are at branch stack/cleanup. Confirmed by reading the code.
- `crates/cjin-rows/src/skip.rs`: `skip` reads a stored "error" as a skip when its output holds "the test was skipped when run", or `pytest_skip` answers, or `cargo_ignored` answers. `cargo_ignored` answers when the output counts "ignored" above 0 and "passed" and "failed" at 0.
- `crates/cjin-store/src/to_remove.rs`: its dispute check uses `cjin_rows::skip`.
