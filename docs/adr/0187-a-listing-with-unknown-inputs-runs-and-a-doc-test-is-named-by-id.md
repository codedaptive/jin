# 0187: A listing whose inputs are unknown runs, and a doc test is named by its id

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Coord-runners' #13358 (tracer-faults-keep, 597f2c09; `runner_for_cargo.rs:40-62`,
  `file.rs:24`, `harness.rs:95-102`). It follows ADR 0175.

## What changed

- **Rule 11.6.** A listing that started a program whose inputs nothing tells is used for its own call and never
  kept, as a listing whose trace lost reads is. Its tests are known, they run in this call, and it never holds the
  root back. A listing that finds no test program where the build said it made one is `build-output-missing` for
  that root, as a run is.
- **Rule 11.5.** For a doc test, Jin names the doc test by its id, not by a program path. rustdoc builds the doc
  test's program and throws it away.

## Why

- **Q1: a hold is wrong, and so is keeping it.** ADR 0175 made unknown inputs a reason to keep a result with the
  widest cover, never a reason to hold. The listing still held its root as pending, so its tests never ran. That is
  the hold 11.5 forbids. Runners proposed keeping the listing with the widest cover. Rule 11.6 already treats a
  listing whose reads are incomplete as one that serves its own call and is never kept, and a listing whose inputs
  are not known at all is the stronger case of the same thing. A listing kept with the widest cover would answer
  only when no tracked file had changed, which buys almost nothing. A missing test program is the same fault for a
  listing as for a run.
- **Q2: name what exists.** `{root}/doc/{target}` is made up from the test id. No file is there, and the user would
  go looking for it. The doc test's id is what the user can find and run.
- **Q3: no change.** A program that is present, whose stored build reads are gone, is 11.5's program whose inputs
  nothing tells: kept, with the widest cover. `build-output-missing` is for a program that is not there (rule 13.1).

## What it costs

A root whose listing started such a program is listed again by the next call.
