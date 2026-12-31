# 0346: A root fault ends a no-progress call only when met before the bound

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-core (#43224, Kong's reading of 10.5). Bob may overturn it.

## What changed

- **Rule 10.5:** a call that saved nothing ends on its root fault, with `no-progress` among the fault lines, only when
  that fault was met strictly before the bound passed. A fault met at the bound or after it is named among the fault
  lines and `no-progress` is last, as 10.5 already said. A bound whose cut left no work ended nothing, so it names
  neither the bound line nor `no-progress`, and the call ends as its finished work and its faults decide.

## Why

10.5 said the root fault, "met first", is the last line, and the next sentence said a fault met at the bound does not
decide how the call ends. For a fault met at the very moment the bound passed, the two read as disagreeing. Rule 9.1
already settles it: a bounded call ends on a fault only when the fault came strictly before. The same paragraph is
where a cut that left no work is most easily mistaken for a bound that ended the call, so it now says so beside the
rule it limits.

## What it costs

Nothing: the wording now says what 9.1 already decided.
