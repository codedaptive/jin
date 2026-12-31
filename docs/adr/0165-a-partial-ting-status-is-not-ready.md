# 0165: A partial Ting status is not ready

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on creator's #12918 (required fast fix: moot and omega blocked on Jin 2.0.15
  `5e64c8dd` with Ting 1.1.4).

## What changed

- **Rule 7.7 has one new not-ready case.** Ting's status answer may:
  - leave out a part Jin reads to judge readiness (such as which files need reindexing);
  - say it did not read that part in time (Ting 1.1.4's `notReadInTime`);
  - give a state or form Jin does not know.

  Any of these makes Ting not ready for the run, so the run is wide (7.8). A part Jin does not read is never a reason.

## Why

- **7.7 already said it, but not in words a coder finds.** "Ting's state never makes a proof a tool fault" covers
  this. Jin 2.0.15 still ended with exit 4, "Ting failed: unrecognised status", because the list of not-ready cases
  named no answer with parts missing.
- **Not ready, not "keep using Ting".** When Ting cannot say which files need reindexing, Jin cannot tell whether
  Ting's picks rest on stale files. Picking from that answer could pass over a test the change reaches. A wide run
  never does: it costs time, never a wrong pass. This is the same reasoning as 0155 for a count that names no files.
- **Only the parts Jin reads.** A field Jin never uses, missing or late, changes nothing Jin decides, so it must not
  send a run wide.

## What it costs

- On a folder where Ting's status is slow, as on a 34,000-file overlay, every proof is wide until Ting answers
  whole. That is slow, but it is correct, and the exit is the run's own. The cure is in Ting: its status answering
  whole on large folders.
