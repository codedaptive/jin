# 0104: Show a proof with no recorded end

- **Date:** 2026-12-18
- **Decided by:** the owner, from the nextest study he commissioned. Astra 6.3 designed it and Fable 5.2 reviewed it over
  three rounds, ending with no disagreement, checked at Jin 4dcb5b7a (creator #11556; moot e46baa13). Designer-Jin
  wrote it into the spec.

## What changed

New rule 12.6, a feedback row, and 9.28 amended.
- **The record.** A `prove` without `--plan` records its start when it opens the store for writing, and closes the
  record when the call ends, including when the caller stops it. The record names the process by its id and when it
  started.
- **What it is not.** It is history, not a mark of work in progress: rule 10.14 does not clear it, and Jin neither
  waits on it nor goes around it. It selects no test, holds none back, removes nothing and makes no dispute.
- **Bound and output.** Jin keeps the newest 20 open records, and `show` names each call with no recorded end.

## Why

After a killed Jin or a restarted machine, the record shows that a proof never finished, without guessing whether a
call in another worktree is still alive. Twenty follows the bounding principle of rule 12.5.

## What it costs

One earlier write per proof. Open records are kept apart from completed calls.
