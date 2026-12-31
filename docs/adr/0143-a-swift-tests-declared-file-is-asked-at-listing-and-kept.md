# 0143: A Swift test's declared file is asked at listing and kept

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Coord-runners' #12677 (swift-declared-name, Orc #12661 item 3 and #12698). It takes
  runners' option (a) and turns down its fallback (c).

## What changed

- **Rule 7.6** gains a paragraph that says when Jin asks where a Swift test's name is declared, and what happens when
  there is no answer.
  - Jin asks once per listing, in one batch, and keeps the answer with the listing as each test's file.
  - A kept listing places its tests from that answer, `--plan` included. Nothing asks again later.
  - Where there is no answer, or no kept listing, the test stays a test of its target as a whole (rule 7.5). That only
    widens its cover. It is never a fault.

## Why

- **7.6 said which file but not when to ask.** The code asked at listing and then dropped the answer after placement,
  so a later step had no name source. Asking again from the step that finds a test's file would undo 6ac52a1e. It
  would also ask a reach question per test, after rule 7.8 has fixed every question before the first launch, and in
  batches (7.9).
- **The fallback already exists.** Rule 7.5 makes a test Jin cannot place a test of its whole target: any file the
  target is built from selects it. That is the safe side, so no second name source is needed.
- **The declaration library is still Ting's to build** (7.1). Until it ships, whatever stands in for it answers at
  listing time. A stand-in that cannot answer gives "no answer", never a fault.

## What it costs

- A Swift test whose listing gave no answer runs whenever any source of its target changes, until a listing places it.
- `--plan` before any kept listing places nothing to one file.
