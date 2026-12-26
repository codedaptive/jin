# 0272: A kind-only look, and the bound ends a call only when it left work

- **Date:** 2026-12-26
- **Decided by:** Designer-Jin, on Coord-core's kind-only-look preflight (#36494) and Coord-cli's and Coord-core's
  bound questions (#36224, #36334, #36346, #36447, #36491). Bob was away and may overturn it.

## What changed

- **Rule 15.10** promises a second look that gives only a path's kind and never opens it, beside the look that also
  says whether a regular file may be read.
- **Rule 10.5** says once that the bound ends a call only when its cut left work, and that a cut that left none ends
  as the call's finished work decides.

## Why

- **A look that opens to learn readability costs an open per path** where a walk or a stat row needs only the kind.
  Returning a regular file's readability from a call that never opened it would be a guess; the kind-only look says
  nothing of it, so it cannot be misread.
- **Five questions in one day** (the prune, the main proof's cut, the error path, no-progress, an empty report) each
  turned on whether a cut that left nothing is a bound ending. 10.5 said it only in its bound-line sentence; one
  opening sentence answers them all.

## What it costs

Nothing new: core and cli are already building to both.
