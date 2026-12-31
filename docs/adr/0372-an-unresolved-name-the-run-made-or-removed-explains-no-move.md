# 0372: An unresolved name the run made or removed explains no move

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering Orc-Jin (#44858; runners #44848, Kong sev 2 on tracer-removes-renames-set).
  Bob may overturn it.

## What changed

- **Rule 15.8, a part that cannot be resolved,** now covers every name the trace shows the run made, removed or
  renamed, not only reads and writes.
  - Such a name is kept in the partial form, saying it did not resolve.
  - Each side of a rename is kept on its own.
  - It is never the run's own in any folder, so it explains no folder's move at the end of the run (rule 12.2).

## Why

The trace now records removes and renames, so that the end look (ADRs 0369 and 0370) can tell a folder's move that
the run caused. A name whose path did not fully resolve cannot say which folder it was in. Keying it by its plain
spelling would let it match a folder it may not belong to, and so explain a move it did not cause. Dropping the flag,
as the set does today, has the same effect. A run kept wrongly is the one error rule 12.2 exists to prevent.

So such a name explains nothing. No blanket rule is needed beyond that. A folder that moved because of that name is
then judged by the rest of rule 12.2: one of its names added or removed is not the run's own, so it has changed. A
folder that moved for reasons the run's other names explain is not affected.

## What it costs

- A run that makes or removes a name it cannot resolve leaves the folder that name changed not kept. In practice this
  is a Windows reserved name used as a folder, an operation that almost always fails, so the cost is rare.
