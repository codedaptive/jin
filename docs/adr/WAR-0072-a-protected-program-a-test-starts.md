# WAR-0072: A protected program a test starts
- **Date:** 2026-12-17. **Was:** ADR 0072. **Decided by:** Designer-Jin; Orc-Jin asked (#10487) after Kong's check of cli request 186 (Coord-cli #10485); ccvcslib's tests met the case (#10427); amended the same day (#10636, #10648).

## What it works around, and why
The system does not let Jin's tracer see a protected program, such as `/usr/bin/ssh-keygen`, `/usr/bin/pgrep` or `/usr/bin/log`.
Before this rule, a test that started one got no result.
ccvcslib had 12 such tests.
Rule 11.5 now runs the test and stores its result.
Only that program's reads are unobserved.
One line per cause per call names the program.

## What could go wrong while it stays in
The ADR's own cost: "A repository file it reads, and that neither the build nor Ting ties to the test, can change without making the result stale".
The user is then told the test is proven, from a stored pass, after a file that only the protected program read was changed.
A test is never held back for this, so the named line is the only sign.

## The proper fix, and its owner
A result whose test started a program Jin could not see takes the widest cover: the whole repository and the declared outside files, as ADRs 0126, 0144, 0175 and 0186 do.
The widest cover is already in the code (`crates/cjin-execution/src/widest_cover.rs`, called from `execute.rs` when a test's inputs are not known). It is not used for a protected program.
Owner: runners.

## The files that implement it
Paths are at branch stack/cleanup. Confirmed by reading the code.
- `crates/cjin-execution/src/check.rs`: `observations` drops every unseen entry for which `cjin_tracer::protected_program` answers, so it never holds the test.
- `crates/cjin-execution/src/take_protected.rs` and `crates/cjin-execution/src/execute.rs`: the protected programs are taken from the causes and passed to the `protected` line; the result is returned.
- `crates/cjin-tracer/src/protected_program.rs`: the forms read as protected (" (TraceForbidden)", " (Protected)", " (cannot prepare traced copy: ", " (cannot start traced copy: ", and `COPY_REASONS`).
- `crates/cjin-runner/src/protected_untraced.rs`: the line "Programs the system protects from tracing ran untraced, as they are normally run: ... What they read while the tests ran was not observed; each test covers what it is built from."
