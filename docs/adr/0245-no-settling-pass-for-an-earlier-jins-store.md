# 0245: no settling pass for an earlier Jin's store

- **Date:** 2026-12-24
- **Decided by:** Orc-Jin dropped set D, settle-refusal-line, as compatibility-only (Orc #27449), under Bob's decision
  that there is no backward compatibility requirement (creator #27419, ADR 0244). Spec text by Designer-Jin.

## What changed

- **Rule 4.23 loses "Settling a store an earlier Jin wrote".** That pass rewrote each stored skip error as a skip at
  the store's first open for writing. Until it finished, a call that only read the store ended as `store-not-ready`,
  with `cjin prune` as the slower path.
- **A row an earlier Jin stored is still judged correctly.** Jin judges it from its kept output each time the row is
  read, as the built code does. The row is never rewritten, and no call waits for it.
- **An error saved now is judged once,** from the whole output before the cut, and kept as skipped. This is
  unchanged.
- **Rules 9.27 and 13.1 lose the settling store's slower path,** `cjin prune`.

## Why

- **The pass existed only for rows an earlier Jin wrote.** Its one effect was to stop reading their text, and the
  refusal existed only while it ran. Both are compatibility-only, which Bob's decision drops.
- **The data stays right without it.** The read-time judgement that is already built keeps an earlier Jin's skip
  error from answering as an error. Rule 12.5 keeps that row's output whole, so the judgement can always be made.
- **No data is deleted or rewritten.**

## What it costs

- **The text of an earlier Jin's error rows is read each time the row is read.** Nothing that was built is removed:
  core's part was never built, and cli's unjoined part is dropped with its folder kept (Orc #27449).

## Correction

- **ADR 0244 and Designer #27456 named rule 4.23 among the rules not to drop.** That still holds for 4.23's read-time
  judgement. It never held for the settling pass, which this ADR removes.
