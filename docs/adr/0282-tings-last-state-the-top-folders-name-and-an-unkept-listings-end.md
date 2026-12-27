# 0282: Ting's last state, the top folder's name, and an unkept listing's end

- **Date:** 2026-12-27
- **Decided by:** Designer-Jin, answering Orc-Jin (#38494, #38520) and Coord-runners (#38430). Bob was away and may overturn it.

## What changed

- **Rule 7.7**: the bound line for the Ting wait ends with `Ting last said <state>`: the last state Ting gave for the
  folder in its own words, or `no state` when it gave none.
- **Rule 8.4** says the repository's top folder is written `.` in every name Jin writes.
- **Rule 9.1** says the faults that outrank exit 5 beside a listing not kept do not include how that listing itself
  ended, which rule 11.1 says is never a listing fault.

## Why

A Windows trial waited 90 seconds for a Ting that never became ready, and the bound line gave no clue why. Writers
stored the top folder's listing as `.` and as an empty name, so lookups by one missed the other. 9.1's "every fault"
read as overriding 11.1's exception for the changed listing's own end.

## What it costs

Edges carries Ting's last state to core, which prints it; every row writer takes `.` from one constant in cjin-rows;
runners' change judge beats only the unkept listing's own end. Rows an earlier call stored with an empty name stay as
they are.
