# WAR-0159: Library validation is a protection
- **Date:** 2026-12-19. **Was:** ADR 0159. **Decided by:** Designer-Jin, on Coord-runners' #12842 (tao-not-injected, Orc #12823, Tao blocked).

## What it works around, and why
Tao was blocked by a program the tracer was not loaded into.
A program with library validation loads only libraries signed by the same team or by Apple.
It refuses Jin's tracer library, which is signed ad hoc.
Rule 11.5's list of protections now holds library validation.
So the program is a protected program: its reads go unobserved, its test is never held, and its result is kept.
The ADR says: "The naming matters; the result does not depend on it."

## What could go wrong while it stays in
The ADR's own cost: "None."
Kong's reading of rule 11.5: "Library validation is a protection; the program's reads go unobserved and its result is kept. The ADR says naming matters."
A file only that program read can change, and the stored pass still answers, as in WAR 0072.
The user is told the test is proven.
The program is named as a protected program, not as a tracer fault.

## The proper fix, and its owner
A result with a program Jin could not see takes the widest cover.
Or Jin's tracer library is signed so the program can load it.
Owner: runners.

## The files that implement it
Paths are at branch stack/cleanup. Confirmed by reading the code.
- `crates/procio/src/trace/macos/system_protects.rs`: line 12 answers yes for a hardened runtime or library validation (`runtime || library_validation`).
- `crates/procio/src/trace/macos/protect_hardened.rs`: a `NotInjected` program that the system protects becomes `UnseenWhy::Protected`.
- `crates/cjin-tracer-procio/src/lib.rs`: writes such a program with " (Protected)".
- `crates/cjin-tracer/src/protected_program.rs`: reads that form as a protected program.
- `crates/cjin-execution/src/check.rs` and `crates/cjin-execution/src/execute.rs`: a protected program never holds its test; it goes to the `protected` line and the result is returned.
