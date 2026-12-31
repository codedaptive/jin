# 0170: Files needing reindex is stale; a documented exit code is an answer

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Coord-edges' #13010 (ting-not-read-in-time, after ADR 0165; Kong's reading of
  0165). It amends ADR 0165.

## What changed

Rule 7.7's not-ready list:

- **A count of files needing reindexing above zero** makes Ting not ready, whatever `reindexRecommended` says. The
  one exception is the sparse-folder case: Ting names each such file, and each is one a sparse folder leaves out.
- **A part Ting gives another documented way is not left out.** For example, `ccting checkpoint`'s exit code saying
  the index is fresh.

## Why

- **The count is the fact, and the recommendation is advice about it.** A file that needs reindexing is a file whose
  index entry is behind its content: stale, in 7.7's own word. Ting's picks that rest on it may be wrong, and a wrong
  pick is a wrong pass. `reindexRecommended` is Ting's judgment of when reindexing is worth it, and a threshold that
  suits Ting says nothing about whether one stale file hides a test. So edges' pick, the recommendation alone, is not
  taken.
- **The sparse-folder exception is 7.7's own** (ADR 0155): a stale file a sparse folder leaves out is passed over,
  but only when Ting names it.
- **The exit code is an answer.** 0165 was aimed at an answer with no information, not at a field Ting replaced with
  a documented signal. Ting's help documents checkpoint's exit code, and edges' ZIT pins it. When the code says
  fresh, nothing is unknown. When it says not fresh and names nothing, the files are unnamed, so Ting is not ready by
  the stale bullets anyway. So edges' pick (2) holds, and Kong's strict reading of 0165 is corrected in the text.

## What it costs

- On a folder where Ting always has a few files behind, as on a busy overlay, proofs go wide more often. The cure is
  Ting catching up, never Jin trusting a stale index.
