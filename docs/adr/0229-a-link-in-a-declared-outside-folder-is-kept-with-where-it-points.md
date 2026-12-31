# 0229: a link in a declared outside folder is kept with where it points

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin, answering Coord-core #24933 (#24963). Under ADR 0228 as written, a test could be
  left with a false green.

## What changed

- **Rule 8.4.** A link under a declared `outside` folder is kept with where it points, as well as its name. A link
  pointed somewhere else is a change, even when the names under it stay the same.
- **Rule 8.4, wording only.**
  - Jin walks each declared folder once per call, and again after a build it runs in that call. Every result that
    carries the folder uses the latest walk, never a walk of its own.
  - Whether a name changed while a run ran (rule 12.2) is seen by looking at the folder again when the run ends.
  - The names hold every path a reader can open, under each link that reaches it, but each folder is read from disk
    only once in a walk.
  - A link that leads back into a folder above it on its own path is listed by its name, with nothing under it.

## Why

- **ADR 0228 left a false green.** A file reached several ways is carried under the name with the fewest links.
  - Example: `ext/l` points to `ext/a`, and both `ext/a` and `ext/b` hold a file `x`. The result carries `ext/a/x`.
  - Point `ext/l` at `ext/b` instead, and the names under the folder are the same as before. `ext/a/x` has not
    changed, so nothing marks the result stale.
  - Yet a test that reads `ext/l/x` now reads `ext/b/x`.
  - Keeping where each link points makes that a change.
- **The wording settles questions the lanes asked.** The check at the end of a run, the walk again after a build
  (whose step clears what Jin had read), and a link that loops were each asked about once (#24933).

## What it costs

Pointing a link elsewhere under a declared `outside` folder reruns the tests whose results carry that folder. Reading
where each link points adds one small read per link to the walk.
