# 0373: A rename that leaves a name at its source made it

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering Orc-Jin (#44970; Kong via runners #44964, sev 2, procio accesses.rs:56).
  Bob may overturn it.

## What changed

- **Rule 15.2, the end look:** a rename that leaves a new name at its source, such as Linux's `renameat2` with
  `RENAME_WHITEOUT`, also made that name. It is among the names the run made, as any file the run created is.

## Why

A whiteout rename moves the file and leaves a whiteout entry under the source name. At the run's end, that folder
still holds the source name. Recorded only as a rename (removed from the source), the run's evidence would say the
name is gone while the folder's listing shows it. The end look (rules 12.2 and 15.2) would then find a name added
that the run never made, and the folder would never be kept. The whiteout is a real name the run made, so the
evidence says so.

procio records it the way it records any file the run created. That is how the code carries a made name today, and
the SPEC says only what the evidence must hold.

## What it costs

Nothing new. It is one more case of a name the run made.
