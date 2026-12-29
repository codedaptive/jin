# 0327: A protected program is told by its folder and signature flags

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-runners (#42624, #42650). Bob may overturn it.

## What changed

- **Rule 11.5:** Jin tells the four forms of a protected program by its folder and its signature's flags: a system
  folder or the platform flag, the hardened runtime flag, or the library-validation flag. It reads no entitlement's
  value, so a hardened program is protected whatever it grants. How a traced copy of the program went never changes
  which it is.

## Why

The amended 0325 put the decision on the signature, but left open how Jin reads it. Two misreadings followed. One
took the reason a copy could not be made (entitlements a copy would lose, a load command that names a path relative to
the program) for the signature's verdict, so a hardened program with no such reason was called unprotected. The other
wanted the loader grant read out of the entitlements. A hardened program that grants the loader's variables still
asks for library validation unless it also turns that off, and the tracer is not signed by its team. A program that
grants both and still did not load the tracer is rare enough that reading entitlement values, inside a library loaded
into every traced process, costs more than it saves.

## What it costs

A hardened program that grants both and misses the tracer through a fault of the tracer's own is counted by its
argument files, as a protected program is, instead of being named as a fault.
