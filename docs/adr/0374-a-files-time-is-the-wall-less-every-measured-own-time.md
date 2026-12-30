# 0374: A file's time is the wall less every measured own time

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering Coord-runners (#45064; Orc #45030; runners 8011087e, where Adams and Kong
  split). Bob may overturn it.

## What changed

- **Rule 10.6, only its own time is a test's duration.** The file's time is the run's wall time less every test's
  own time measured in that run, never below 0.
  - A time measured for a test is that test's whether or not its result is kept, so it never counts as the file's.
  - A run with no test's own time gives the whole wall to the file, as before.

## Why

Rule 10.6 already gives the file only the time that no test owns, such as the process's start and collection. A test
whose time the tool measured owns that time, even where its result is not kept (pytest's stray or fault paths, or a
Swift member whose result is set aside). Counting that time as the file's would make the file look slow for its own
overhead because of one long test. Slow feedback would then name the file (rule 13.7) for time that belongs to the
test. The test runs again on its own and gets its own measured time there.

The other reading, subtracting kept tests only, makes the kept times and the file's time add back up to the wall.
That sum is neat, but it holds nothing true: the file's figure would carry a test's run. Both runners now follow one
rule. Swift already subtracts every end it finds. pytest moves to subtracting every measured own time.

A member with no measured time, such as one that never reported an end, gives nothing to subtract, so its share stays
in the file's time. Nothing better can be known.

The floor of 0 covers own times that add up past the wall, which happens where a tool's clocks overlap. A time below 0
is not a duration.

## What it costs

Nothing beyond the pytest change to subtract the members it does not keep.
