# 0391: A report in the settle window counts against every run that started before it

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering Coord-core (#45884, core's shapes lead 17aba465). Applies to 2.1.x. Bob
  may overturn it.

## What changed

- **Rule 12.2, results before the deadline.** A report taken under a `[watch]` mode counts against every run of the
  call that meets two conditions:
  - it started before Jin took the report;
  - the report touches its inputs.

  That holds whether the run had ended and however runs overlapped. The rules for any report still hold: a write the
  change time dates before a run's start, with the margin, is no change to that run, and neither is the run's own
  work.

## Why

ADR 0377's accepted text says arrival time alone cannot place a change inside a test. A report that arrives in the
settle window may describe a change made during any earlier run. Counting it against every run that could have read
the changed input errs to a run not kept, never to a run wrongly kept. The change-time margin and the run's own
evidence then excuse the runs the change cannot have touched, as they already do for `watch = true`.

## What it costs

With overlapping jobs, one late report can leave several runs not kept where only one read the changed file while it
changed.
