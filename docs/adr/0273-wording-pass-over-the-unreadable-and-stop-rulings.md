# 0273: Wording pass over the unreadable-path, stop and run-count rulings

- **Date:** 2026-12-27
- **Decided by:** Designer-Jin, writing down answers given on 2026-12-26 to Coord-cli, Coord-core, Coord-runners and
  Orc-Jin (#36574, #36599, #36682, #36684, #36716, #36729, #36811, #36824, #36839, #36922, #36936, #36968, #36978).
  Bob was away and may overturn it.

## What changed

- **Rule 4.25** says which unreadable paths a call names (the ones it meets), the three line kinds and their shared
  ending, what "the tests that depend on it" are, and on which node's line each path is named.
- **Rules 7.8 and 9.1** say a save of what finished is a result or a receipt and bookkeeping is not one, that the
  bound or told line never stands in for a fault's line, and that "stop" in 9.1 means a failing test or build.
- **Rules 10.3 and 10.5** point from 10.3 to 10.5's "a cut that left none ends nothing", and say a launch passed
  over before the bound leaves no moment the work stopped.
- **Rule 11.6** separates a file the tool cannot collect that Jin can read (a listing matter) from one Jin cannot
  read (never a fault, 4.25).
- **Rule 15.3** names `tool-missing` for a runner's own tool not installed, and tells test runs started from the runs
  Jin ended.
- **Rule 15.10** says a link that reaches nothing is absent to the look, and that runners ask the look.

## Why

Each answer was settled from the spec but took reading across rules; leads asked the same questions more than once.
Writing them where a lead looks first stops the repeats.

## What it costs

Nothing new: every lane is already building to these answers.
