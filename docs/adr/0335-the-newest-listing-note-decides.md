# 0335: The newest listing note decides

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-core (#42983, Kong's three sev 1 points on kept-file-roles-set).
  Bob may overturn it.

## What changed

- **Rule 15.15 (new):** core keeps a note of each listing of a root, with how it ended and, when it ended well, its
  files' roles. The newest note decides. A listing that failed is noted with no roles, even when it is not kept as a
  failure or its state cannot be read, and such a note never answers as a kept failure. No older note stands in for a
  newest one that failed, holds no roles or cannot be read, and roles carry forward only from the newest. The program
  reads notes only through core's readers.

## Why

ADR 0333 said `tests-for` never lets an older listing's roles stand in behind a newer one that failed. Two paths broke
that: a carry-forward walk that skipped past a failed or role-less newer note, and a failed listing that was never
noted when its state could not be read, which left the older note newest. Noting every failed listing, with no roles,
makes "newest" true. A note that holds no reads must never be taken as a kept failure that answers (rule 11.6 keeps
none whose reads Jin did not see), so it only stands as the newest.

`show` prints what is stored, so it gives the newest listing's ending as stored, with no answering check. The program
had read the note's layout directly; now it reads through core, as house rule 2 asks, which makes the notes a promise
between zones.

## What it costs

After a failed listing, `tests-for` gives none of that root's tests until a listing ends well.
