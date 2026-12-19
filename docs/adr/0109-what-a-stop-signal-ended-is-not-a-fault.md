# 0109: What a stop signal ended is not a fault

- **Date:** 2026-12-18
- **Decided by:** Designer-Jin, on Coord-cli's three questions (#11630), taking its first two recommendations.

## What changed

Rule 10.10 gains two lines.
- **Every verb.** A Jin told to stop exits 5 whatever the verb, as the exit table's row 5 already says ("or Jin was
  told to stop", with no verb named).
- **What it ended is not a fault.** A run the stop ended, a call to Ting or git included, is counted among the runs it
  ended. It is never a tool fault or a stop. A stop or a tool fault the call met before the signal still outranks exit
  5 (rule 9.1).

## Why

- **The stop is the cause.** A Ting call cut short because Jin was told to stop says nothing about Ting, git or the
  code. Exit 4 would send the caller to a slower path that has nothing to fix, while the same command repeats the work.
- **Rule 9.1 still orders real outcomes.** A test that failed, or a fault met before the signal, keeps its rank.

## What did not change

Closing a Windows console needs no text. The grace is 2 seconds (ADR 0097's amendment, rule 10.10). That is inside
the time Windows gives a console's handler before it ends the process, so the handler holds until the runs are ended.

## What it costs

Nothing new.
