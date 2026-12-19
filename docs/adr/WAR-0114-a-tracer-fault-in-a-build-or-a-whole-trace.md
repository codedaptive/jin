# WAR-0114: A tracer fault in a build, or in a whole trace
- **Date:** 2026-12-18. **Was:** ADR 0114. **Decided by:** Designer-Jin, on runners' three cases (#11762).

## What it works around, and why
Runners met three cases where the tracer failed around a build.
Rule 11.5 now says:
- A build whose trace lost reads (`ReadLost` in a Cargo build) is used. The program is named.
- A tracer that cannot start, or a trace Jin cannot read, is a tracer fault. The run goes on untraced and is named.
- A tracer the system does not let trace is protection. Nothing is named.
In each case the build and its results are kept.

## What could go wrong while it stays in
The ADR's own cost: "Reads the tracer lost cover nothing. A change to an input only they would have recorded does not make the results stale, until the tracer is mended."
Kong's reading of rule 11.5: "A build whose trace lost reads is used; its results are kept."
The user is told the tests are proven from stored passes, after a file only the lost reads would have recorded was changed.
ADR 0157 rests on this WAR.

## The proper fix, and its owner
Results from an untraced or lossy run take the widest cover until the tracer is mended.
ADR 0135 does this only for declared outside files. ADR 0157 only stops a lossy listing being kept.
Owner: runners.

## The files that implement it
Paths are at branch stack/cleanup. Confirmed in part.
- `crates/cjin-runner-cargo/src/rebuild.rs`: drops the unseen entries the tracer accepts, takes out the protected programs, then writes the note "the tracer could not see {} while building {}." The build is used.

Not confirmed: the part where the tracer cannot start, or Jin cannot read the trace, and the run goes on untraced.
`crates/procio/src/trace/untraced.rs` exists and was not read.
