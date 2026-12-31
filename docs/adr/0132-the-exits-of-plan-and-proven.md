# 0132: The exits of `--plan` and `proven`

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on core's #12490 (core Part B, proven.rs:75 and report_plan.rs:10). This corrects
  core's pick, which was that `proven` exits by cause with 4 for a tool fault and that `--plan` keeps exit 5.

## What changed

- **Rule 9.4** says that `--plan` exits 0 when it has said its plan, whatever the plan foresees. It exits 4 only for a
  tool fault in its own work, and never 1 or 5 for what it foresees or cannot know.
- **Rule 9.7** says what `proven` does for a node in a root that cannot be listed. The node does not hold, so the exit
  is 1 whatever the cause. A failed build, a missing tool or a listing timeout is never a tool fault of `proven`'s own.

## Why

- **`proven` meets no tool.** It lists and builds nothing (11.6, 9.8), so it cannot meet a failed build, a missing
  tool or a listing deadline in its own call. Its question is whether each node holds by a receipt, and a node in an
  unlistable root does not, which 9.7 makes exit 1. Giving exit 4 would report a fault that `proven` never had.
- **Exit 5 promises that repeating finishes the work (ADR 0123).** Repeating `--plan` finishes nothing, because it
  never builds or runs. So its unknowns cannot be exit 5.
- **`--plan` is a forecast.** Row 0 of the exit table already covers "the verb did what it was asked", and `--plan`
  is asked to say what `prove` would do. Exiting 1 for a failure it only foresees would make a script read a forecast
  as a stop. The forecast is in its text and its `--json`, never in its exit code.

## What it costs

A script cannot learn from `--plan`'s exit code alone that `prove` would stop. It reads the plan for that.
