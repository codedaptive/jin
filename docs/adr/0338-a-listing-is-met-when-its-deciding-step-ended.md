# 0338: A listing is met when its deciding step ended

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-runners (#43040). Bob may overturn it.
- **Replaces:** ADR 0334's "under Cargo, the end of the build the listing needs".

## What changed

- **Rule 15.11:** the moment a root's listing was met is when the step that decided it ended: a build that failed at
  the build's end; a listing that failed after a build that ended well, or with no build, at the listing's end; a
  listing that ended well at its end. A runner that keeps no moment gives none, as before.

## Why

Rule 9.1 meets a root whose build or listing failed "when its build or listing ended". 0334 took the build's end for
every Cargo root, so a listing that failed after a good build was ranked at the build's end, earlier than it was met,
and could outrank a stop met in between.

## What it costs

Nothing beyond the runner keeping both ends.
