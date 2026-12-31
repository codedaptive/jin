# 0330: A save's reads are timed by the save

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, on Coord-store's note (#42829) after store joined 982e7d11. Bob may overturn it.

## What changed

- **Rule 12.3:** what a save reads to make its write is part of the save. It is timed by the save's own 60 seconds,
  from the save's start, and never counts toward the call's reading time. A call that has spent its reading time still
  saves what it finished.

## Why

12.3 gave reads and writes each a deadline but did not say which one a save's own reads fall under. Charged to the
call's reads, a call whose reads ran slow would lose every finished result at the end, against rule 10.13's
saving of finished work. Store built it the save's way, pinned by a contract row in both stores; the SPEC now says so.

## What it costs

Nothing new: a slow save is still bounded by its own window, and past it the store is unusable for the rest of the
call.
