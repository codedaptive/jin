# 0013: An earlier results file is kept in the store

- Date: 2026-12-02
- Decided by: Designer-Jin, on Coord-cli's question through Orc-Jin, taking the pick they both made. Section 8 already
  said Jin removes nothing it did not start. Section 10 did not say where the moved file ends up.

## What changed in the spec
- **Section 10, "A results file must be this run's".** Before a `junit` or `tap` run, Jin moves any file already at
  the `results` path into the store (`.jin/`), not into its own scratch folder. The report names where the file went.
  Only `ccjin clean` removes it, by its age counted from when Jin moved it.
- **Section 8, "Evidence outlives cleanup".** The moved files are named beside the logs as removed only by
  `ccjin clean`.
- **Section 6, the `clean` row.** `ccjin clean` also removes moved results files older than the age it is given.
- **Section 8, "A learning run", the same day** (asked by runners, through Orc-Jin; decided by Designer-Jin).
  `ccjin learn` also moves an earlier results file into the store and names it in its report. That file is the one
  thing a learning run may leave in the store. `ccjin reproduce` and a sealed run work in a scratch copy, so they move
  nothing in the user's folder.
- **Sections 6, 7 and 10, 2026-12-03** (asked by receipts; decided by Designer-Jin). The `clean` row says a log's age
  counts from when the log was written, and that a moved file whose move time cannot be read is kept: with no move
  time, `ccjin clean` has no age to compare, and Jin removes nothing it cannot account for. Section 7's list of what
  the store holds names the moved results files. Section 10 points to "Evidence outlives cleanup" in section 7, where
  that paragraph is; where this record says section 8 for that paragraph, section 7 is meant.

## Why
Section 10 put the earlier file in Jin's scratch folder, and the scratch folder is removed when the run ends. So
`ccjin run` and `ccjin learn` deleted a file the run did not make, which section 8 forbids. Moving the file away is
still needed, because whatever is at the path after the run must be the run's own. Keeping it in the store treats it
as the store treats a log: it stays on the machine, the report says where it is, and the one sweep the user asks for
removes it. Measuring age from the move, rather than from the file's own time, means an old file is not swept the
moment it arrives.
