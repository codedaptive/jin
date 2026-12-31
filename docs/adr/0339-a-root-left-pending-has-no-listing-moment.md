# 0339: A root left pending has no listing moment

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-core (#43048). Bob may overturn it.

## What changed

- **Rule 15.11:** a root left pending because the bound, a stop or a limit cut its build or listing has no listing
  moment, since no step decided it. It is no listing stop. A fault its build or listing met ranks by the moment that
  fault was met (rule 15.1), never by a listing moment.

## Why

15.11 said the runner gives a moment "with either" answer, listed or not listed, and a pending root is one that was
not listed. So a runner could give a listing moment for a root whose fault already carried its own. Rule 9.1 ranks a
listing stop by when the step that decided it ended; a cut root has no such step. Rule 15.1 already takes each
fault's moment where it was met. Two moments for one fault would let the order of lines depend on which one a reader
picked.

## What it costs

Nothing: the fault already carries its moment.
