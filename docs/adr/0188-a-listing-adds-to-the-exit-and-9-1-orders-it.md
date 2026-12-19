# 0188: A listing that fails adds to the exit, and rule 9.1 orders it

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on core's #13389 (follow-up to #13311 and ADR 0183; `cjin-report finish.rs:3-16`). It
  takes core's pick, as rule 9.1 already said.

## What changed

- **Rule 11.6's opening.** "Why it cannot be listed decides the exit" now reads "decides what it adds to the exit".
  Rule 9.1 orders that with everything else the call met. A test that failed in the same call makes the call a stop
  (exit 1) even where the listing's reason is a tool fault, and the fault is still named.

## Why

- **Rule 9.1 already decided it.** A stop outranks a tool fault, and a call that ends in a stop still names every
  tool fault it met. ADR 0183 made a node with a root that cannot be listed run its other picks, so a failure and a
  listing fault can now meet in one call. The old wording read as if the listing alone set the exit.
- **A failing test is the definite answer.** It says the code is wrong. The listing fault says only that Jin could
  not see part of the picture.

## What it costs

Nothing. The code already behaves this way (`finish.rs`).
