# 0003: Duration words, with no zeros

- Date: 2026-11-28
- Decided by: Bob (#3278, MISSIONS-from-gortex-2026-11-28.md, Jin item 4). That an unmeasured time is null, not
  absent, was decided by Orc-Jin. Recorded by Designer-Jin.

## What changed in the spec
SPEC-tensile-2026-11-20.md section 7, the `time` row: an optional `durations` member `{wall, cpu, build}`, each
`measured`, `pending`, `not_observed`, `not_applicable` or `invalid_order`. With it present all three time keys are
there, a number when measured (zero is valid) and null otherwise; without it wall and CPU are numbers. A text that
breaks this is not a receipt. An answer shows a time that was not measured as its word, never as a number.

Section 16, the saving: the seconds saved are the union of the answered runs' measured walls, so overlapping walls
count once, rounded once (item 4: overlapping walls are never summed).

## Why
A zero that means "not measured" reads as a measurement. A word says what is known, and a null cannot be mistaken
for a time.
