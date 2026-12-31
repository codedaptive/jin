# WAR-0083: A process a protected program starts, or a tool's sandbox holds
- **Date:** 2026-12-18. **Was:** ADR 0083. **Decided by:** Orc-Jin, for the runners order req176 (#10950), after Tao's G7 (creator #10945, relaying Tao-Creator #36061); Designer-Jin wrote the text and widened it to processes further down (#10951); Orc-Jin ruled the sandbox case (#10952).

## What it works around, and why
Tao's G7 stopped with "Jin cannot run, for creator" on 16 tests.
SwiftPM runs its manifest programs inside `/usr/bin/sandbox-exec`, and the tracer reported them as `ReadLost`.
Rule 11.5 now says a process started by a protected program, directly or further down, goes unobserved.
So does a process inside a tool's sandbox.
Neither is a tracer fault, and neither ever holds its test.
The sandbox is named once per call.

## What could go wrong while it stays in
The ADR's own cost: "A real fault in the tracer below a protected program, or inside a tool's sandbox, goes unreported".
Kong's reading of rule 11.5: "A process started by a protected program or a sandbox is unobserved; it never holds its test."
A file that only such a process read can change, and the stored pass still answers.
The user is told the test is proven, and no fault line says a read was lost.

## The proper fix, and its owner
A result with a lost process covers its package or the repository.
The lost process is still written to the fault log.
Owner: runners.

## The files that implement it
Paths are at branch stack/cleanup. Confirmed in part.
- `crates/procio/src/trace/macos/traced_result.rs`: `TOOL_SANDBOXES` holds `/usr/bin/sandbox-exec`; `tool_sandbox` finds the sandbox a missed process runs in, and the process is then noted as the sandbox with `UnseenWhy::Protected`, not as a `ReadLost` fault. A `ReportRecord::Protected` program is noted the same way.
- `crates/cjin-execution/src/check.rs` and `crates/cjin-execution/src/take_protected.rs`: an entry read as protected never holds its test; it goes to the `protected` line.

Not confirmed: a line of its own for "a process a protected program starts, further down".
The file shows the protected program named as Protected and nothing named for what it starts.
