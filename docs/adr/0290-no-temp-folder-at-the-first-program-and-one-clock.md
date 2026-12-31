# 0290: No-temp-folder at the first program, and one clock

- **Date:** 2026-12-27
- **Decided by:** Designer-Jin, answering Coord-core, Coord-cli and Orc-Jin (#40641, #40690, #40758, #40761, #40764, #40816). Bob was away and may overturn it.

## What changed

- **Rule 8.6** says every listing needs the scratch home as a test does, so `no-temp-folder` is met at the first
  program Jin runs for the call, a listing or a test, at that moment. The root whose listing met it has its tests
  unknown. It ranks by its moment, and a call that runs no program, `--plan` included, never meets it.
- **Rule 9.1** points its moments to rule 15.1.
- **Rule 13.5** says a log Jin cannot write is said as a finding.
- **Rule 15.1** gives the call one clock and one start for every moment and for the bound's deadline. Each moment is
  taken where it was met, in whichever zone met it, and handed back across that zone's interface.

## Why

Rule 8.6 said `no-temp-folder` was met when the first test would start, but a listing needs the same scratch home
and meets it first. So a call whose listing could not start ended with the moment of the walk's end, or not at all.
Five rounds of review found a fault, stop or cut with no moment, or one a later handler stamped. Rule 15.1 said
moments are taken where met, but not that one clock and one start serve every zone. Rule 13.5 left open how the
unwritten log is said.

## What it costs

Core carries a listing's `no-temp-folder` with its moment and ranks it against stops and cuts. That code is already
built (squash 858a86a8). Runners and edges hand moments across their interfaces; a later conversion order makes this
one shared type. No code waits on the 13.5 text.
