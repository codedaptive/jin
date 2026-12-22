# 0202: show prints a stored result's output

- **Date:** 2026-12-19, landed 2026-12-22
- **Decided by:** Designer-Jin, on a show-stopper from moot (creator, NK #80540: three AMK doc tests failing on every
  join, and `ccjin show` would not take the result id, so no lane could read why) and Coord-cli's #14094 with Kong's
  findings. It was held with the other spec joins until Orc #21783 lifted the holds. Landed with the damaged-record
  rule develop's 12.3 now gives (Designer-Jin #21361).

## What changed

- **Rule 9.28:** `cjin show <result id>` prints the output stored with that result, as the store keeps it (rule
  12.5), with no further cut by rule 10.11. An id the store does not hold is the tool fault `usage`. A skip says the
  test did not run. A damaged record is named as missing and `show` exits 0. A store Jin cannot use as a whole ends
  the call as `store-not-ready`, exit 4.
- **Rule 9.6:** the text report gives each row's result id as `answered <outcome> <test> (result <id>)`, and the same
  for a result a run saved.
- **Rule 13.1:** the `usage` row names an operand a verb does not take and a result id the store does not hold.

## Why

- **A stored failure must be readable.** Jin answers a failure from the store without running the test again (rule
  4.18). Without a way to read the output stored with it, a lane is told a test fails and cannot see why, short of
  going around Jin. The report and `--json` already give the result id; nothing took it.
- **Not cut again.** Rule 10.11 bounds what a report shows so that answers stay small. Here the caller asked for one
  result's evidence by name, so cutting it would hide the part they asked for.
- **A damaged record is missing, not a fault.** The held text of 2026-12-19 made an unreadable output, and a store
  Jin cannot use, the fault `internal`. Since then rule 12.3 settled both for every verb: a damaged record is missing
  and no fault (show exits 0), and a store Jin cannot use as a whole is `store-not-ready` (rule 7.8). `show` follows
  them, so it has no rule of its own.

## What it costs

A long output prints as stored. A caller who wants less pipes it through `tail`.
