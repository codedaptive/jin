# WAR-0086: An ignored test's failure is stored as an error
- **Date:** 2026-12-18. **Was:** ADR 0086. **Decided by:** Designer-Jin, on Orc-Jin's request (#11063), after Jin's creator passed on moot's block (#11060).

## What it works around, and why
This WAR covers one part of ADR 0086: a real failure of an ignored test is stored as an error.
Rule 6.9 and the option `prove --include-ignored` stay a decision: an ignored test runs only when asked.
The case was moot's block: ignored tests that need a live service failed when the service was out of reach.
So the failure of an ignored test is stored as an error, and `forget` clears it once the service is back (rules 4.18 and 9.27).

## What could go wrong while it stays in
The ADR's own cost: "A real fault in the code that only an ignored test catches shows as an error, not a failure, and `forget` can clear it."
The user is told the test could not finish, where its assertion failed on the code.
After a `forget` nothing stored says the code is wrong.

## The proper fix, and its owner
Let the test or `jin.toml` name the live service.
Report "could not finish" when the service is out of reach.
Keep a failed assertion a failure.
Owner: runners.
A `jin.toml` key for the live service would be core's (`crates/cjin-config`).

## The files that implement it
Paths are at branch stack/cleanup. Not confirmed.
The place where an ignored test's failure is stored as an error was not found.

These files were read and hold the decision part, the `--include-ignored` option:
- `crates/cjin/src/prove/prove_args.rs`: the option.
- `crates/cjin-procedure/src/ask.rs`: `pub include_ignored: bool`.
- `crates/cjin-procedure/src/select.rs` and `crates/cjin-procedure/src/ignored_line.rs`: the pick and the line for ignored tests.
- `crates/cjin-runner-cargo/src/libtest_args.rs`: the arguments passed to the test program.
- `crates/cjin-outcome/src/cargo_status.rs`: how Cargo's status for a test is read.
