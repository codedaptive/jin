# WAR-0132: `--plan` exits 0 whatever it foresees
- **Date:** 2026-12-19. **Was:** ADR 0132. **Decided by:** Designer-Jin, on core's #12490.

## What it works around, and why
This WAR covers one part of ADR 0132: the exit of `--plan`.
Rule 9.7 stays a decision: `proven` exits 1 for a node in an unlistable root.
Rule 9.4 says `--plan` exits 0 when it has said its plan, whatever it foresees.
It exits 4 only for a tool fault of its own.
So a forecast that `prove` would stop, or could not know, ends with the same exit as a forecast of a clean run.

## What could go wrong while it stays in
The ADR's own cost: "A script cannot learn from `--plan`'s exit code alone that `prove` would stop."
Kong's reading of rules 9.4 and 9.7: "`--plan` exits 0 for a failing forecast. A close call, kept WAR: a script gating on `--plan` reads 0."
A script that gates on the exit code is told all is well where `prove` would stop.

## The proper fix, and its owner
Give a forecast its own exit code, or a `--json` field a script must read.
Then 0 never stands for "would stop" or "cannot know".
Owner: core (the exit is made in `crates/cjin-report`).

## The files that implement it
Paths are at branch stack/cleanup. Confirmed in part.
- `crates/cjin-procedure/src/report_plan.rs`: marks the report as a plan and fills its findings and size.
- `crates/cjin-report/src/lib.rs`: the plan's last line, "plan: nothing was listed, run or written; {size}. {wide}exit {}", printed with the report's exit.

Not found: the line that makes a plan's exit 0.
`crates/cjin-report/src/finish.rs` was read. Its `exit_code` has no case for a plan.
