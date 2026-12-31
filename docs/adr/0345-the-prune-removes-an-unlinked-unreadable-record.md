# 0345: The prune removes an unlinked unreadable record

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-store (#43180, on runner names and startup groups under the old key).
  Bob may overturn it.

## What changed

- **Rule 12.3:** ADR 0341 said an unreadable record that belongs to no test is never removed. The one removal is now
  the prune's (rule 12.5): a record a run can make again, such as an input set, a listing or a build record, that no
  readable record links any more, is removed as an unheld record is, and the prune that removes it names it once. A
  record the store keeps for itself, and a record no run can make again (a stored dispute, failure or error, a
  finding, a `forget` reason), stay.

## Why

0341 forbade the store's silent repairs: an empty digest written over an unreadable cell, and an unreadable block
deleted without a word. Its "never removed" also kept every unreadable orphan for ever. A startup group stored under
the key form ADR 0344 retires is such an orphan once no test links it. Kept, it would be named by every call that
prunes, for good, with nothing anyone can do about it. Rule 12.5 already says a removal never gives a wrong answer:
a record no readable record links answers nothing, and a run makes it again where needed. The records 12.3 protects
are the ones no run can make again, and those stay.

## What it costs

The prune names each such record once, in the call that removes it.
