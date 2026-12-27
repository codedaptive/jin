# 0274: How a call ends: a bound that cut nothing, work not yet known, the first end reached, a failed wait

- **Date:** 2026-12-27
- **Decided by:** Designer-Jin, writing down answers given on 2026-12-27 to Orc-Jin, Coord-core and Coord-runners
  (#37106, #37262, #37305, #37388, #37655, #37927). Bob was away and may overturn it.

## What changed

- **Rule 9.1** says a bound whose cut left no work is no moment the work stopped, so a fault met after it is ordinary.
- **Rule 10.5** adds a third kind of work the bound left: work Jin cannot yet name as tests or roots, such as a git
  call cut before git named the change or after every root was listed, said as a count not yet known; and a call
  that passed over launches before the bound never says the bound passed.
- **Rule 10.10** says every end after the signal counts as ended, a failed wait included; an end seen at the signal's
  moment counts as after it; a test run ending in the grace keeps its finished tests and its exit code judges no
  test; and the first end condition reached (own limit, bound, stop) decides, with a stop and a limit at the same
  moment going to the stop.
- **Rule 15.3** says a failed wait seen at or after the bound or the stop is that end's, and a failed wait on a run
  Jin did not stop is the tool fault `internal`, carried with the moment it was met.

## Why

Leads met each case while building the stop and the bound, and each answer took reading across rules 9.1, 10.3, 10.5,
10.10 and 13.1. Writing them where a lead looks first stops the repeats.

## What it costs

Nothing new: every lane is already building to these answers.
