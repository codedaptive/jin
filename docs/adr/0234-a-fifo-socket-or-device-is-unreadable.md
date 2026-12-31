# 0234: a FIFO, socket or device is unreadable

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin, answering Coord-core #25434 (#25437), where the spec was silent.

## What changed

- **Rule 4.25.** A path that is a FIFO, a socket or a device is unreadable, wherever Jin meets it: tracked, declared
  `outside`, or reached through a link.
- **Jin never opens such a path.** It only looks at what kind of path it is.
- **A change of kind is a change.** A path that turns into such a kind during a run, or out of it, has changed.

## Why

- **A read can wait forever.** Jin cannot read such a path's bytes, so by rule 4.25 its state is unreadable.
- **It is not "not checked".** That state means the check deadline cut the check before it reached the path (rule
  10.13). Here Jin did look at the path and declined to read it.
- **Unreadable already has the right rules.**
  - A path that stays unreadable for the whole run is no change, so the run is kept.
  - It never compares the same at a later call, so its tests run again.
  - The call names it once, with its tests.

## What it costs

A result that depends on such a path never answers from storage, so its tests run at every call that picks them.
