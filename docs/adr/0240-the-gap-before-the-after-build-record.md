# 0240: the gap before the after-build record

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin, answering Coord-runners #25712 (#25714) on two points Kong raised against ADR 0237.

## What changed

- **Identity holds on Windows too.** There the identity is the volume and the file's index on it. Before, the
  identity was empty on Windows, so it compared nothing there.
- **The wait is checked.** Where times are stamped in whole seconds, Jin waits before it takes the record. It reads
  the stamp and identity at the build's end and again when it takes the record. If they differ, the file has changed.
- **The limit is restated.** A write by anything else during the build, or within the same stamp tick right after it,
  that leaves the bytes and mode the build wrote is not seen. A write by a process of the run is seen from the trace.

## Why

- **An identity that is always empty proves nothing.** A file replaced on Windows would have matched.
- **The wait opened a gap.** On a file system with whole-second stamps, the record could be taken up to 2 seconds after
  the build ended. Anything written in that time would have been taken as the build's. Reading the stamp twice
  closes the gap, except within the tick the build itself wrote in.
- **Systems with nanosecond stamps do not wait.** They take the record at once, so the gap there is only the time to
  read the file's details.

## What it costs

- **One more read of each file's details** on systems with whole-second stamps.
- **Proven on Windows.** The Windows identity depends on the OS.
