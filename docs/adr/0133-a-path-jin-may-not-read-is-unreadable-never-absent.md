# 0133: A path Jin may not read is unreadable, never absent

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Orc-Jin's #12491 (decision unreadable-exists, from core #12483, removal gap
  aee39476). It keeps Orc's option (b), a state of its own, and sets aside (b)'s stable comparison.

## What changed

- **New rule 4.25.** A file whose bytes Jin may not read, or a path in a folder Jin may not search, is unreadable,
  never absent, and Jin never reports it as removed.
  - It never compares the same between calls, not even to an earlier unreadable state. So what depends on it does not
    hold at the next call, and its tests run fresh where picked.
  - A path that stays unreadable for the whole of a run is no change while the run runs, so the run is kept.
  - It is never a fault, and each call names it once. The feedback table gains a row for it.

## Why

- **Recording it as absent was wrong in the other direction.** It turned a permission problem into a removal, which
  is a false report.
- **A stable token would hide changes.** Under option (b) as filed, `unreadable` would equal `unreadable` from one call
  to the next. A path in a folder Jin may not search gives no length or time at all, so its content could change
  behind the permission and the stored result would go on answering. That breaks the rule that a result answers only
  where its inputs are shown to be the same (12.3: what Jin cannot read is missing). The same holds for the
  `unreadable:<len>:<mtime>` that aee39476 gives a file, because length and time are not bytes.
- **Within a run the question is different.** 12.2 asks whether a file changed under the run. A path that is
  unreadable at both ends shows no change, and treating it as changed would mean the run is never kept. Every call
  would then exit 5, the loop ADR 0123 rules out. So the run is kept, and its failures count. Its pass only goes
  unused later.
- **Not a fault (house rule 3).** Jin goes around the permission problem by running fresh.

## What it costs

A test that reads a path Jin may not read runs at every call where it is picked, until the permission changes.
