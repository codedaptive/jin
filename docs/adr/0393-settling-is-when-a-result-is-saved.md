# 0393: Settling is when a staged result is saved

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering Coord-store (#45919, on #45779 and #45882). Applies to 2.1.x. Bob may
  overturn it.

## What changed

- **Rule 12.2, a new bullet: what settling is.** Under a `[watch]` mode, a run's results stay the call's own until the
  call settles them.
  - Until then they replace nothing, register nothing, allow no receipt and end no hold. Earlier results, answers and
    holds stand.
  - They are not records the stored history gives.
  - Each keeps the time its run ended.

  Settling is the one moment they are saved, as 12.3, 12.5 and 15.6 mean a save. Unsettled results a dead call left
  are removed as rule 10.14 removes what a dead process left.

## Why

ADR 0377 said an unsettled result answers no call. Store pointed out that 12.3 and 12.5 make a replacement take
effect at the write, and that 15.6 promises every record that is not forgotten. So "answers no call" alone would let
a staged result still replace an older one, or show up in the history. Making settle the save point keeps every one
of those rules true unchanged: they simply apply at settle instead of at run end.

Store's design fits this: private staging owned by the call, the run-end time kept, and ordinary cleanup for
abandoned staging. The interface is a narrow settlement trait that core wires in. That follows house rules 2 and 3,
and changes none of the eight implementations outside store's zone, which defaults or required methods on the
existing interface would force.

## What it costs

- A result is visible to other calls up to `settle_ms` later than its run's end.
- One more store operation per call under a `[watch]` mode.
