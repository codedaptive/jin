# 0297: No-temp-folder wins a tie

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-cli (#41150, answer #41159). Bob may overturn it.

## What changed

- **Rule 9.1:** of faults met at the same moment, `no-temp-folder` counts as met first; the others keep the order
  Jin added them.

## Why

Rule 9.1 broke every tie by the order Jin added the faults. Jin keeps a no-temp-folder fault apart from the other
faults it met, so no single add order spans both, and none is stable when listings run at once. The spec settles
its other ties by a named precedence (rules 10.5 and 10.10). A no-temp-folder fault kept every test from starting,
so it is the one that ranks first.

## What it costs

None. Init's ending already lets a no-temp-folder fault win a tie (crates/cjin/src/verbs/met_fault_ending.rs).
