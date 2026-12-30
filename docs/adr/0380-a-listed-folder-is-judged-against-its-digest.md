# 0380: A listed folder is judged against its listing's digest

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering core (#45589). It applies in 2.0, which is frozen to correctness fixes.
  Bob may overturn it.

## What changed

- **Rule 12.2, a folder the run listed.** Jin keeps a listing as a digest, never its names. A moved folder is
  explained when one set of names gives the digest of the names the run listed. That set is:
  - the folder's names at the end,
  - without the names the walk passes over or the names the run made,
  - with the names the run removed but did not make put back.

  When the run made or removed a name before it listed the folder, or made a name that was already there, the
  digest does not match. The folder has then changed: the look errs to a run not kept, never to a run wrongly kept.

## Why

ADR 0379 said a listed folder's names at the end must match the names the run listed, with the run's own names left
out on both sides. The end look holds only the listing's digest (cjin-rows Row, cjin-evaluator walk_outside.rs). So
it can take names out of the end side but not out of the listed side. Core's example shows the problem. The run
lists {keep, own}, then removes own. Both sides should compare as {keep}, but the listed side is the digest of
{keep, own}. Putting back the names the run removed rebuilds that listed set from the end, so the example is kept.

A name the run both made and removed is a temporary file. Putting it back would add a name the listing never had,
so it is left out.

Carrying the listed names through the run would be exact. It would need a new carrier across cjin-rows,
cjin-evaluator and runners' cjin-execution. That is new work, and the freeze leaves it for 2.1. What the rebuild
misses costs a repeated run, never a wrong answer.

## What it costs

- A run that changes a folder's names before listing it, or replaces a name already there, is not kept and repeats.
  The run's own trace explains the move, but the digest cannot show it.
