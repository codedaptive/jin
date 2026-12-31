# WAR-0193: A Cargo test target behind required features
- **Date:** 2026-12-19. **Was:** ADR 0193. **Decided by:** Designer-Jin, on Orc-Jin's #13513 (creator #13510, moot GLK; runners building (a) in #13511).

## What it works around, and why
A Cargo test target can name `required-features` that its package does not turn on by default.
Rule 11.7 says such a target is not listed, built or run, and is never a fault.
Jin uses no feature options of its own.
The output says once how many targets were left out and names them.
No receipt counts it.

## What could go wrong while it stays in
The ADR's own cost: "Tests behind non-default features are never proven by Jin."
Kong's reading of rule 11.7: "A target behind required features is not run, and no receipt counts it; exit 0."
The user is told exit 0, and the receipt reads as whole, while those tests never ran.

## The proper fix, and its owner
The naming line is being built on the cleanup branch now.
The remaining loosening is that the target is never run.
Let `jin.toml` name the features a root's tests are built with.
Or count each left-out target as tests with no result, so the receipt is partial.
Owner: runners. A `jin.toml` key for features, or counting a left-out target against the receipt, is core's.

## The files that implement it
Paths are at branch stack/cleanup. Confirmed by reading the code.
- `crates/cjin-runner-cargo/src/off_by_default.rs`: `off_by_default` reads a package's `required-features` and gives the targets that are off by default.
- `crates/cjin-runner-cargo/src/build_cargo.rs`: line 84 uses it.
- `crates/cjin-runner-cargo/src/harness.rs`: `is_off` leaves such a target out at two places, with the line "dropped {}: the required features of {root}'s {kind} target {target} are off by default, so it is not a test target of the run; nothing runs or is stored for it".

Not found: a once-per-call line that counts and names the left-out targets.
A search of `crates/cjin-runner-cargo/src` found only the per-target "dropped" line.
