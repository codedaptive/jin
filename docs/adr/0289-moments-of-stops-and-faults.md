# 0289: The moments of stops and faults

- **Date:** 2026-12-27
- **Decided by:** Designer-Jin, answering Orc-Jin, Coord-core, Coord-cli and Coord-runners (#40237, #40351, #40371, #40464, #40469, #40485, #40525, #40527, #40572, #40587). Bob was away and may overturn it.

## What changed

- **Rule 7.8** calls the history write a later save, and names a failed fault-history write as a fault met.
- **Rule 9.1** says when each stop and fault is met, ranks listing stops in walk order with or without a cut, gives
  each failed root its own line, and names each tool fault once, at its earliest moment, with that meeting's text.
- **Rule 9.23** says a tool fault met before the file is written creates nothing either.
- **Rule 10.4** says the permit's first yes spends the first launch, and that being told to stop, not a test's stop,
  ends every launch; a failed build ends only its own root.
- **Rule 10.5** rests its first bullet on rule 9.1's rank.
- **Rule 11.5** makes a pytest root that lost reads inputs not known even when it saw its own file.
- **Rule 11.6** says every kept listing answers for its own root alone.
- **Rule 13.5** writes the fault log once, before the ending is printed.
- **Rule 15.1** has core hand back each stop and failed root with its moment, taken where met, and gives the program
  the one placement of a failed listing's stop.

## Why

Builders read "first met first" without knowing when anything was met. Handlers stamped moments late, a cut walk
ranked stops by kind instead of position, and a kept failed listing answered for a nested root. Rule 10.4's "a stop"
was read as exit 1's, so one failed build stopped every launch. Rule 11.5 promised a pytest root kept reads the code
rightly does not keep. The program copied core's placement of a listing stop.

## What it costs

Core stamps moments where met and hands them back with each stop; runners carry a run's end moment and end a failed
build at its root; cli drops its own listing-stop placement and writes the fault log once. The code for 11.5 already
does this. No code waits on this text.
