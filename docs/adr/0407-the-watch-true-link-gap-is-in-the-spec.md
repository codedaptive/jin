# 0407: The watch = true link gap is in the spec

- **Date:** 2026-12-30
- **Decided by:** Designer-Jin, on Kong's question after ADR 0406 (Orc #46524). Applies to 2.1.x. Bob may overturn
  it.

## What changed

- **Rule 12.2.** With `watch = true`, a folder a listing reaches only through a link the call's walk did not follow
  is unwatched: the look at the run's end alone judges it, as by default, and a name that came and went there goes
  unseen. ADR 0406 left this open; the rule now says so where builders read it.
- **Rule 12.2, line width.** The watch paragraphs are wrapped to the section's width.

## Why

ADR 0406 recorded the gap only in the ADR. Builders build from the spec, and 12.2 read as if every folder a run
depends on were watched with `watch = true`. A gap the spec does not state reads as a promise.

## What it costs

Nothing beyond the words. The gap waits for a correctness case, as ADR 0406 said.
