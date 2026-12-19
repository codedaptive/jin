# 0139: A listing whose input changed while it ran is not kept

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Orc-Jin's #12610 (decision listing-build-changed, from runners' harness-snapshot
  #12590). It takes Orc's pick.

## What changed

- **Rule 11.1** gains a paragraph about a listing, or the build it needs, during which a file it read or is built
  from changed. It is treated as a run is under 12.2:
  - it is not kept;
  - its root is listed again at the next call;
  - the call exits 5.

  It is never a listing fault.

## Why

- **The same cause gets the same outcome.** ADR 0123 says a run whose inputs moved under it is not kept, because it
  may have read a file in one state and be stored against another. A listing and its build read files in the same way,
  and the code already treated a run's build so (Pending). Only the listing's build stayed Fatal, because 12.2 named
  runs alone.
- **Exit 5 fits.** Repeating the same command lists the root against the new state and finishes, which is what exit
  5 promises (ADR 0123).
- **Fatal was a false stop.** It treated a file moving during the call as if it were a fault in the code or the tool,
  which house rule 3 forbids.

## What it costs

A root whose inputs change during every listing is never kept, and each call exits 5, as ADR 0123 accepts for runs.
