# 0123: A run whose inputs changed while it ran is not kept

- **Date:** 2026-12-18
- **Decided by:** Designer-Jin, on Coord-cli's question (#12068, a Kong finding of severity 3). This narrows Coord-cli's
  pick, which named every pending test, to the one case the same command finishes.

## What changed

- **Rule 12.2.** A run during which a file it read or is built from changed is not kept: it may have read the file in
  one state and be stored against another. Its tests are left to run, and the next call runs them again. A failure
  the run reported is still kept (rule 4.21).
- **The exit table.** Exit 5 names this case beside the bound and the stop signal.

## Why

- **Exit 5 promises that repeating finishes the work.** Its last line is "Repeat the same command". A run thrown away
  because its inputs moved under it is finished by the next call, which sees the new state and runs the test again.
- **Not every pending test fits.** The code also left a test pending, and held it until its inputs changed, for
  reasons the spec answers otherwise:
  - a program the tracer could not see, a child that never announced itself, or a trace Jin could not read: rule 11.5
    keeps the result and names the program;
  - a process the test left running: rule 10.12 reads the outcome from what the run printed, and the process never
    changes it;
  - a run that reports nothing of the test it was asked for: rules 5.9 and 5.10 make it an error.

  Given exit 5, a test held until its inputs change would send a caller round the same command for ever.
- **The rule was missing.** The code already threw such a run away (`changed_since`), but the spec never said so.

## What it costs

A test whose inputs change during every one of its runs is never kept. It runs again on every call, and each call
exits 5.
