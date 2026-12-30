# 0396: Build records settle; findings and learned programs do not

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin. Answers Coord-core (#46014, from runners #46010) and Coord-store (#46002). Takes in
  Kong's note via Orc (#45959). Applies to 2.1.x. Bob may overturn it.

## What changed

- **Rule 12.2, what settling is.**
  - Each build record a run or listing of the call made now settles with that run or listing. It goes when that run
    or listing is not kept.
  - Findings, pending findings and the fact that a test starts a new program on every run are still saved as they are
    made, in every mode.
- **Rule 12.2, order within a settlement.** Results that settle together are saved in the order their runs ended,
  measured at full precision. So replacement works as if each had been saved at its run's end. Rules 4.1 and 4.23
  still compare times as stored.
- **Rule 10.13, the whole-call row.** Under a `[watch]` mode, a call the bound ended goes on for up to `settle_ms`
  after the cut. This writes into the row what ADR 0395 already decided.

## Why

The test for whether a record settles is whether a later call answers from it. If one does, a report that withdraws
the run must take that record with it.

**Build records.** A later call answers from a build record instead of making a traced build (rule 12.5: a removed
build record means the unit is built again under trace). Core argued that "its build reads stay true". That fails
when the reported change touched a file the build itself read: the record could then pair bytes the build never saw
with the program it made. A later result could take its coverage from that record, and could pass wrongly. Settling
build records with the run or listing that made them closes that hole. When a run is withdrawn, the cost is one traced
build at the next call, which can be recovered. Withdrawing the record only when the report touches the build's own
reads would be more precise, but it needs logic per report for little gain.

**What stays direct.**
- **Findings and pending findings** record what the call found. No answer rests on them.
- **A test that starts a new program on every run.** This record only makes that test's later results cover every
  file the repository tracks (rule 11.5). If it is wrong, those results go stale more often, but they never pass
  wrongly.

That agrees with core's pick for these three.

**Order.** Replacement removes the result it replaces (rule 12.5), so the order the results are applied in decides
what survives. Applying them at full precision makes one settlement match a series of saves at each run's end. Times
stay at millisecond precision as stored, so a tie reads back exactly as a tie between ordinary saves does.

## What it costs

- Store's settlement now covers build records too.
- A withdrawn run costs one more traced build at the next call.
