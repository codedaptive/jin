# 0262: A special file is never waited on, even one that appears while Jin looks

- **Date:** 2026-12-26
- **Decided by:** Designer-Jin, on Coord-core's preflight for outside-special-kind (#35557). Bob was away and may
  overturn it.

## What changed

- **Rule 4.25 is reworded.** A FIFO, socket or device is unreadable also where Jin only looks whether a path is there.
  Jin learns a path's kind in a way that never waits, even when the path turns into such a kind while it looks, and
  never reads one. The old words "never opens it" go: opening without waiting, then asking the open file its kind, is
  how the kind is learned safely.

## Why

- **The rule exists so a call never hangs.** Looking at the kind first and opening the path after leaves a moment in
  which the path can become a FIFO, and the open then waits for a writer that may never come. A hang is worse than any
  wrong answer Jin could give: the call neither finishes nor says it could not.
- **The safe way is cheap.** Open without waiting, ask the open file what it is, and read only a regular file. The
  system library this needs is already part of Jin's build.
- **A path only looked at counts too.** A regular file that becomes a FIFO has changed (rule 4.25's last sentence);
  recording the FIFO as a file would hide that change.

## What it costs

One helper that opens a path without waiting, in the crate that reads paths for their state, used by every read
there. Systems with no such special files in the tree, such as Windows, keep their plain read.
