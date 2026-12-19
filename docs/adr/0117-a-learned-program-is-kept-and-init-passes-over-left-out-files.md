# 0117: A learned program is kept, and init passes over left-out files

- **Date:** 2026-12-18
- **Decided by:** Designer-Jin, on runners' question (#11817, from a Kong sev 1) and edges' (#11809), sent on by
  Orc-Jin (#11831), taking both picks.

## What changed

- **Rule 4.9.** A run that read a left-out path stores no result. What Jin learned from that run about what its tests
  are built from is not a result, and it is kept. An example is a program a test started that the repository builds.
- **Rule 7.7.** A left-out file Ting names stale or pending is passed over by `init` as by `prove`. `init` neither asks
  Ting to catch up for it nor waits on it.

## Why

- **What a learned program does.** It adds the program's build inputs to what the test is built from (rule 4.13).
  More inputs can only make a result stale sooner and never let a stale one answer (rule 11.8). It says nothing about
  whether the code passes, which is what rule 4.9 keeps out of the store.
- **The 7.7 bullet already said "never".** Without the filter, `init` in a sparse folder would ask Ting to catch up on
  files that can never be on disk, wait its 30 seconds, and end as `ting-not-ready` every time
  (`init.rs:360`, `init_own.rs:119`).

## What it costs

Nothing new.
