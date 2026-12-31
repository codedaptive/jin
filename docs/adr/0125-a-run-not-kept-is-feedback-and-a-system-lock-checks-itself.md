# 0125: A run not kept is said as feedback, and a lock the system holds checks itself

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Orc-Jin's #12229, which filed decisions pending-in-findings (Coord-cli #12201) and
  lock-mark-pid (Coord-runners #12217, a Kong finding of severity 2).

## What changed

- **The feedback table** gains a row for rule 12.2. A run that is not kept because a file it read or is built from
  changed while it ran is said once, as feedback. The row names the file and the tests left to run.
- **Rule 10.14** gains a paragraph about locks the system holds. A file lock is such a lock, and it is a mark that
  checks itself. The system drops it when its process ends, so taking the lock is the check, and the mark needs no
  process id or start time beside it. This holds only when nothing reads the lock file's presence or contents as work
  in progress. A Jin that takes a lock a dead process held still removes what that process left half made.

## Why

- **Exit 5 needs its reason.** A call that exits 5 tells the caller to repeat the same command. Without a line saying
  what moved, a caller sees no cause, and cannot tell this case from a bound or a stop. The spec also says that every
  piece of feedback is a row in the table. cli's accept-pending rows already assert that the line is there.
- **Rule 10.14 asks for the check, not the fields.** Bob's rule is that no mark a dead process left holds anything
  back. A file lock already meets it through the kernel, with no window for a reused process id. A process id and
  start time added beside it would be a second check of the same thing.
- **A leftover file is still a leftover.** Once the lock is free, the lock file and a half-made copy can remain.
  Reading either one as a live mark would bring back the stale mark the rule forbids. So only the lock counts, and
  the half-made work is still cleared.

## What it costs

A lock that the system does not drop when its holder dies (a lock on a network filesystem that the server keeps)
would break the paragraph's premise. Jin's state folder is local, so this does not arise today.
