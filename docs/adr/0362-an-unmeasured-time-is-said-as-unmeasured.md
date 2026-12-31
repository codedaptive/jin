# 0362: An unmeasured time is said as unmeasured

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering core (#43896, unmeasured-duration). Bob may overturn it.

## What changed

- **Rule 4.24:** the ran line gives `unmeasured` in place of `<seconds>s` when the test's own time was not measured.
- **Rule 9.6:** a row's `seconds` is the test's own measured time. It is `null`, with the key present, where that time
  was not measured and where the row answers from no run, such as a pending row. It is never `0.0`.

## Why

ADRs 0358 and 0361 made a test's duration its own measured time only, so a test run inside a Cargo file run has none.
The SPEC had no form for that. `0.0` and `0s` read as a test that took no time, which is a false measurement. A missing
key would break readers that expect every row to have the same keys. `null` with the key present follows how rule 9.6
already gives `result_id` and `reason`. The pending row's `0.0` was the same false measurement.

## What it costs

core's row and line forms change, and so does any test that pins `0.0` for a pending row.
