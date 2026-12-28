# 0325: Protected programs in builds and failed listings

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-runners (#42513, #42520, #42612) and Kong's check of puusmvso#1.
  Bob may overturn it.
- **Replaces:** WAR-0072's and WAR-0081's reading that the outcome of a traced copy makes a program protected. A copy
  that could not be prepared, could not be started, did not load the tracer, or whose program changed during the run
  makes nobody protected: the program's own signature decides (Coord-runners #42624).

## What changed

- **Rule 11.5, a compile missing from the trace:** it is explained by a protected program or a tool's sandbox seen in
  that build. The build is used whether or not it is explained; the fault is named and never ends the build.
- **Rule 11.6, a failed listing's reads:** a listing that ran untraced, or whose trace has a fault in the tracer, is one
  whose reads Jin did not see. A protected program or sandboxed process in it is not; it counts by its argument files,
  as in a test, and the failed listing is kept with what was seen.

## Why

11.5 said a missing compile is explained by a protected program or sandbox "that started it". But the compile is not
in the trace, so its parent cannot be seen; "seen in that build" is the closest Jin can tell. The difference is only
whether `no compiler trace` is named, since the unit's inputs come from its `.d` file and the build is used either way.
One order read "not explained" as an error that dropped the build. The text now says outright that it never does.

11.6 kept no failed listing "whose reads Jin did not see", while 11.5 treats a protected program's unobserved reads as
no fault and never a reason to hold. Read literally, a build that started `sleep` lost its listing for reads 11.5 says
do not count. A protected program in a listing now counts as it does in a test.

Protected means the system keeps the tracer out: rule 11.5's four forms, a tool's sandbox, and a system that does not
let the tracer trace (which leaves the run untraced, so its failed listing is still not kept). A traced copy is Jin's
way of seeing more of a program; how that attempt went says nothing of the program's signature. So when a copy cannot
be prepared, cannot be started, does not load the tracer, or its program changed during the run, the program is what
its signature makes it: protected where rule 11.5's forms keep the tracer out (a system program, guarded
entitlements, the hardened runtime without the loader grant, library validation), and otherwise a fault in the
tracer. Calling every failed copy protected would keep a listing that lost the reads of a program Jin could have
traced. Calling every failed copy a fault would drop the listing of a build that ran `ssh-keygen` or `cp`.

## What it costs

Whether the signature keeps the tracer out is decided once, where the copy is chosen, and carried with the program's
unseen entry as a typed value; `protected_program` reads that value, never the copy's message text. Builds whose
failed copy was of a program the signature does not protect name the fault and keep no failed listing.
