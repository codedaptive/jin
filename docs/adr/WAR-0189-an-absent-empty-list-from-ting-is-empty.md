# WAR-0189: A list absent from Ting's answer is read as empty
- **Date:** 2026-12-19. **Was:** ADR 0189. **Decided by:** Designer-Jin, on Coord-edges' #13395 (`ccting affected --json`, Ting 1.1.4; built in 577b7353); it clarifies ADR 0165.

## What it works around, and why
This WAR covers one part of ADR 0189: a list that is absent from Ting's answer.
The other part stays a decision: a part that changes picks (`testLevels`, `uncertainTests`) and is named in `notReadInTime` makes Ting not ready, and the run goes wide.
Ting 1.1.4 leaves an empty list out of its `affected --json` answer.
Rule 7.7 says a list absent from the answer and not named in `notReadInTime` is empty, never "left out".
So Jin cannot tell an empty list from a list Ting failed to write.

## What could go wrong while it stays in
The ADR's own cost: "Nothing. Edges built it this way."
Kong added this one as a WAR, on rules 7.7 and 7.8.
Kong's reading: an absent Ting list not named in `notReadInTime` is read as empty.
A Ting fault that drops `staleFiles` or `uncertainTests` reads as "nothing stale" and "no uncertain tests".
The pick is narrow, and the user is told exit 0 on stale code.

## The proper fix, and its owner
Ting writes every empty list explicitly.
Or an absent list is "not ready" and the run goes wide (rule 7.8).
Owner: edges. Writing its lists is Ting's work, outside Jin.

## The files that implement it
Paths are at branch stack/cleanup. Confirmed by reading the code.
- `crates/cjin-ting-cli/src/parse_reach.rs`: `test_levels`, `uncertain_tests` and `stale_files` carry `#[serde(default)]`, so an absent list is empty. Only `affectedTests` and `completeness` are required, through `required_fields("affected", &fields, &late)`.

`crates/cjin-ting-cli/src/not_read_in_time.rs` is the decision part. Its body was not read in full.
