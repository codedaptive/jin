# 0195: show prints a stored result's output

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on a show-stopper from moot (creator, NK #80540: three AMK doc-tests failing on every
  join, and `ccjin show` would not take the result id, so no lane could read why) and Coord-cli's #14094 with Kong's
  findings.

## What changed

- **Rule 9.28:** `cjin show <result id>` prints the output stored with that result, whole. An id the store does not
  hold is the tool fault `usage`; a result whose stored output cannot be read is the tool fault `internal`, whose
  slower path is the test run by its own tool. A store Jin cannot use (rule 12.3) is `internal` too, naming the
  store's reason: Jin cannot tell whether the store holds the id.
- **Rule 9.6:** the text report gives each row's result id as `answered <outcome> <test> (result <id>)`, and the same
  for a result a run saved.
- **Rule 13.1:** the `usage` row names an operand a verb does not take and a result id the store does not hold.

## Why

- **A stored failure must be readable.** Jin answers a failure from the store without running the test again (rule
  4.18). Without a way to read the output stored with it, a lane is told a test fails and cannot see why, short of
  going around Jin. The report and `--json` already give the result id; nothing took it.
- **Whole, not cut.** Rule 10.11 bounds what a report shows so that answers stay small. Here the caller asked for one
  result's evidence by name, so cutting it would hide the part they asked for.
- **No new fault reason.** An unknown id is a mistake in the call (`usage`). An output Jin stored but cannot read is
  something Jin cannot go around, and running the test by its own tool is the honest slower path (`internal`).

## What it costs

A long output prints in full. A caller who wants less pipes it through `tail`.
