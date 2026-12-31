# WAR-0073: `init`'s advice rests on uses Ting is sure of
- **Date:** 2026-12-17. **Was:** ADR 0073. **Decided by:** Jin's creator ordered the merge part (#10474 (3), from dan-2x #10464); Designer-Jin settled the rest at Coord-cli's request (#10493) after Kong's check of wo-cli-187.

## What it works around, and why
Ting marks a use uncertain when it bound the use by name only (rule 6.6).
On dan-2x such uses gave 23 merge pairs, and `init` would have merged 18 kits.
Rule 9.11 now counts an uncertain use toward no advice: no merge, no one-way test file, no proposed level (rule 9.14) and no placement (rule 9.15).
The pair lines still show it.

## What could go wrong while it stays in
Some uncertain uses are real uses.
The ADR's own cost: `init` places such a test in its own zone. A change in the other zone does not rerun it at the zone level until the read is seen and reported (rule 4.10), or Ting learns to bind the use.
The user is then told a zone is proven while a test that really uses the changed zone did not run.

## The proper fix, and its owner
Ting binds the use properly. Until then, drop uncertain uses from merge advice only, and keep them for placement and level.
Owner: cli (`crates/cjin` and `crates/cjin-zonemap`).
The binding itself is Ting's work, outside Jin.

## The files that implement it
Paths are at branch stack/cleanup. Confirmed by reading the code.
- `crates/cjin/src/verbs/split_uses.rs`: keeps as sure only the files not in `reach.uncertain`, and returns the uncertain ones apart.
- `crates/cjin/src/verbs/own_uses.rs`: uses that split.
- `crates/cjin-zonemap/src/reach.rs` and `crates/cjin-zonemap/src/survey.rs`: carry the uncertain uses apart from the sure ones.
- `crates/cjin-zonemap/src/report.rs`: the line "Files Ting bound by name only (its uncertain uses) are counted apart and count toward no advice below."

Not read: `crates/cjin-zonemap/src/advice.rs` and `crates/cjin-zonemap/src/proposed_level.rs`.
