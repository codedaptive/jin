# WAR-0119: A compile missing from the trace is built from its dependency file
- **Date:** 2026-12-18. **Was:** ADR 0119. **Decided by:** Designer-Jin, on runners' question (#11978); it sets aside runners' pick (Fatal).

## What it works around, and why
A build's trace can hold no record of one compile.
Runners' pick was to make that fatal.
Rule 11.5 instead builds the unit's inputs from the `.d` file beside its output.
The compiler is named with the reason `no compiler trace`.

## What could go wrong while it stays in
The ADR's own cost: "A file the compiler read that it does not list in its `.d` file goes unobserved for that unit".
Kong's reading of rules 11.5 and 4.13: "A compile missing from the trace is built from its `.d` file; a read it did not list goes unseen."
Such a file can change, and the unit's tests keep their stored results.
The user is told the tests are proven on code that would now build differently.

## The proper fix, and its owner
Mend the tracer.
Until then, the unit's tests cover the whole package, as ADR 0182 does when there is neither a trace nor a `.d` file.
Owner: runners.

## The files that implement it
Paths are at branch stack/cleanup. Confirmed in part.
- `crates/cjin-runner-cargo/src/provenance.rs`: a unit with no compiler trace is an error ("no compiler trace for {}") only when nothing was unseen. Otherwise the unit goes into the `unobserved` set and the build goes on.

Not confirmed end to end: the hand-off from the `unobserved` set to the `.d` file.
`crates/cjin-runner-cargo/src/build_with_dep_info.rs` holds `build_with_dep_info`, called from `crates/cjin-runner-cargo/src/file.rs` and `crates/cjin-runner-cargo/src/runner_for_cargo.rs`. Its body was not read.
