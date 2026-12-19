# 0189: An empty list Ting leaves out is empty

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Coord-edges' #13395 (`ccting affected --json`, Ting 1.1.4; built in 577b7353).
  It takes both of edges' picks, and clarifies ADR 0165.

## What changed

- **Rule 7.7.** Ting names the parts of its answer it did not read in time (`notReadInTime`). It leaves out a list
  that has nothing in it, such as `staleFiles` or `uncertainTests`. A list that is absent from the answer and not
  named in `notReadInTime` is empty, never "left out". A part that changes which tests are picked, such as
  `testLevels` or `uncertainTests`, named in `notReadInTime` makes Ting not ready, and the run is wide.

## Why

- **`notReadInTime` is the documented way Ting says a part was not read.** Rule 7.7 already said that a part Ting
  gives another documented way is not left out. An absent list that Ting does not name as unread is Ting saying it
  has nothing in it. Reading it as missing would make every clean answer from Ting 1.1.4 "not ready", and every run
  wide.
- **What Ting did not read, Jin cannot trust as empty.** Uncertain tests and test levels change which tests run.
  If Ting did not read them in time, a narrow pick could leave out a test it should run.

## What it costs

Nothing. Edges built it this way.
