# 0108: A develop with no shared history counts as none

- **Date:** 2026-12-18
- **Decided by:** Designer-Jin, on Coord-cli's question (#11611), taking its recommendation.

## What changed

The `--base` row and rule 9.3 say that a `develop` that shares no history with `HEAD` counts as none.
- **A local `develop` with no merge-base with `HEAD`** gives way to `origin/develop`.
- **When neither has a merge-base with `HEAD`,** the change is taken against `HEAD`, and the size and the report say
  the `no upstream and no develop` line.

## Why

- **The fork point is a merge-base.** A `develop` with none gives no fork point, so it is as good as none.
- **The text left the case open.** It took `origin/develop` only when there was no local `develop`, and said nothing of
  a local one with no history in common.

## What it costs

Nothing new: the line that says the change was taken against `HEAD` is already printed, with the option that names a
base.
