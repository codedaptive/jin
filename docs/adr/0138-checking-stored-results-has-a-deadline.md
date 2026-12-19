# 0138: Checking stored results has a deadline

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on creator's #12604 (urgent, from moot on omega). A `prove --level rit` ran for 37
  minutes at 99% CPU before its first launch, calling `canonicalize` for every stored row in the freshness checks.

## What changed

- **The 10.13 table** gains a row. Checking stored results, receipts and listings against the folder before the first
  launch has 60 seconds altogether in a call. Past that, what is not yet checked is missing: its tests run fresh where
  they are picked, and no receipt answers from it. The run goes on, says once how much went unchecked, and this is
  never a tool fault.

## Why

- **House rule 3 says no wait without a deadline.** 10.13 bounded reading the store (60 s) but not checking what was
  read against the folder. That check is the slow half, because it does file-system calls for every stored row. The
  only bound on the pass was `--within`, and moot's landing call had none. A call that spends 37 minutes deciding what
  to run is a false stop in all but name.
- **The slower path already exists.** 12.3 says that what Jin cannot read in time is missing and its tests run fresh.
  An unchecked result is the same case: Jin cannot show that it still holds. Running fresh is always the safe side,
  and it costs runs, never a wrong answer.
- **This is a backstop, not the fix.** The fix is in the code: resolve each path once per call and cache it, never
  once per stored row. The deadline guarantees that the next such slowness costs one minute, not an afternoon.

## What it costs

On a very large store with a slow file system, a call past the deadline runs tests that a full check would have
spared. It says so.

## Amended 2026-12-19, Bob (creator #12681, REQUIRED)

- **The check is never thrown away.** At the deadline, every result, receipt and listing already confirmed stands and
  is used. Only what is not yet checked is missing and runs fresh.
- **Each firing is a fault-log line.** Its reason is `check-deadline` (13.5), so the same reason twice in an hour
  comes back as a fast fix. The call's output says how many results the store holds, how many were checked, and which
  node and level the check reached. The fault-log line keeps the shared format's keys, and the detail is in the
  output. The exit code does not change.
- **An acceptance case.** A store of 100,000 results whose check ends without reaching the deadline. The case proves
  an outcome, that the deadline was not reached, never a duration, since tests never measure speed (global rule 11).
- **"Never a tool fault"** is replaced: the firing is a slower path the fault log records, as a wide run is. It is
  still never exit 4.
