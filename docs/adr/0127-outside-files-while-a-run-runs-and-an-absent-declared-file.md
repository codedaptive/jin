# 0127: Outside files while a run runs, and an absent declared file

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Orc-Jin's #12278. The question came from Kong on core 53624af5, stacked as
  879a444b.

## What changed

- **Rule 8.1** says that the rule also holds while a run runs. A change to an undeclared file outside the repository
  is never a change to the run's inputs under 12.2. That covers a file a test read, a compiler, and a utility a test
  started.
- **Rule 8.2** says how an absent declared file is compared. A declared `outside` file that is absent is compared as
  absent, so creating it is a change, as removing it is. This holds between runs and while a run runs.

## Why

- **Undeclared outside files are not inputs (8.1).** Since they never make a result stale, a change to one during a
  run cannot make the run's result wrong. Watching them would keep runs from being kept for no gain. Compilers and
  utilities are tools, which their own tests answer for.
- **The repository asked for a declared file.** If the file appears, the result may change, whether or not it was
  there before. Recording only present files leaves a hole: a file created during the run, or between runs, would go
  unseen. So absence is a state, and the in-run check compares it too.

## What it costs

The in-run check gains one row for each declared `outside` file, present or absent. There are few of them.
