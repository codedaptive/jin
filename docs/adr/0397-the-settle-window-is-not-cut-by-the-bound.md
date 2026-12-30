# 0397: The settle window is not cut by the bound

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering Coord-core (#46024, gap 1). Applies to 2.1.x. Bob may overturn it.

## What changed

- **Rule 10.13, its opening.** Under `--within`, each deadline is cut to the time the bound leaves. The settle window
  is now named as the one exception.
- **Rule 10.13, the settle row.** The `settle_ms` deadline is never cut by `--within`. A call the bound ended waits
  out the window after the cut, so it may end up to `settle_ms` past the bound.

## Why

ADR 0395 has a call the bound ended still settle what finished, with the wait outside the bound. ADR 0396 wrote this
into the whole-call row. But 10.13's opening still cut every deadline to the bound. A builder following that sentence
would cut the window to zero after a bound cut, and would leave results unsettled that 0395 means to save. The
exception is now stated where the general rule is.

## What it costs

Nothing beyond the words.
