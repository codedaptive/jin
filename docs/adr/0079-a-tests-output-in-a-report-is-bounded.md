# 0079: A report shows at most the last 50 lines and 16 KiB of a test's output

- **Date:** 2026-12-17
- **Decided by:** Designer-Jin, at Coord-core's request (#10632, order message-bound, Orc-Jin #10620 item 4). The
  orchestrator ordered the fix as a bug (#10382) after Dan's report (#35208), and the numbers are the orchestrator's.

## What changed

New rule 10.11: for each test whose output a report shows, the report shows at most the last 50 lines and at most
the last 16 KiB of that output.

- **Both reports have the same bound:** the text report and the `message` of `--json`. The `--json` row of rule 9.2
  points to the rule.
- **The cut keeps whole lines.** It cuts inside a line only when the last line alone is longer than 16 KiB, and never
  inside a character.
- **A cut output says so.** One line before what the report shows says how many lines and bytes are not shown.
- **Only what is shown is bounded.** The outcome is read from the whole output, and the store's copy is not cut.

## Why

- **One answer reached 300 MB.** `ccjin prove --json` put a failing test's whole output into `message`
  (`crates/cjin-report/src/json.rs:38-39`), and the answer grew past 300 MB. Dan read it whole, and one of its joins
  grew to 60.9 GB. Dan now caps what it reads on its side, but every other caller still gets the whole output.
- **This is rule 10.9's intent.** No message Jin hands over may grow in a way that can fail. Rule 10.9 names growth
  with paths, tests and zones. What a test prints is a fourth source of growth, and it is the one that failed.
- **Why the end of the output.** Test tools print the failure last: libtest's panic and assertion, pytest's `E` lines
  and the file and line, XCTest's error line. The last 50 lines hold the failure and what led up to it.
- **What 16 KiB costs a large run.** 16 KiB a test keeps a report of 2,000 failing tests (the size rule 10.9's
  acceptance case uses) under about 32 MB, where before a single test had no limit.
- **One bound for both reports.** Agents read the text report as much as the JSON. Both now cut the same way, so
  they say the same thing.

## Structure

The bound is one pure function in the report crate, which builds both reports: text in, text out. The JSON entry and
both places in the text report where a test's output is printed call that same function (house rules 1 and 4).

## What it costs

- **A cause printed early can be cut.** When a test prints a lot after its failure, the report shows only the tail:
  for example, a panic message followed by a long backtrace, or a test that goes on printing after its first
  failed assertion.
- **The whole output cannot be read through Jin.** The store keeps it, but no verb prints it.
- **Many failures still add up.** A report grows with the number of failing tests it shows, by at most 16 KiB and one
  line for each.
