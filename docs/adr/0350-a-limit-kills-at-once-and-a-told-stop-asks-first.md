# 0350: A limit kills at once, and a told stop asks first

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-runners (#43382, fix-forwards lyyprnqv#5 and #6). Bob may overturn
  it.

## What changed

- **Rule 10.10** says a run Jin stops at its own limit, at a deadline or at the bound is killed then, with every
  process it started, on every path and platform: no request to end first and no wait after. Only a told stop asks
  first.
- **Rule 10.10's grace** says that on Windows nothing is sent at the signal: the 2 seconds still run, and what still
  runs at their end is killed.
- **Rule 10.10's grace** never carries a run past its own limit. A limit that passes inside the grace kills the run
  then, and the run still ended by the stop, which came first.

## Why

ADR 0161 made the told stop's 2 seconds the whole wait and left Jin's own stops on procio's kill grace "for now".
The two code paths then disagreed: one sent `SIGTERM` at the limit and waited up to 15 seconds, and the other killed
at once. A told stop asks first because it interrupts healthy work that may still finish, and a test that finishes
in the grace is kept. A run at its limit has nothing left to win: rule 10.10's first end reached has already decided
how it ended, so a test that finishes later changes nothing, and Jin ends every process it can prove the run started
whatever the run cleaned up. Any wait there only delays the call and overruns the bound.

On Windows Jin has no request it sends to a run's processes, so there is nothing to send at the signal. The grace
still has a use there: a test that finishes in it is kept.

A limit inside the grace is killed at the limit because no rule lets a run go on past its own limit. The stop still
decides how the run ended, so its unfinished tests stay work left, not errors.

## What it costs

A test cut at its limit gets no chance to clean up after itself. Its processes are still ended by Jin, but a file it
meant to remove stays until something removes it.
