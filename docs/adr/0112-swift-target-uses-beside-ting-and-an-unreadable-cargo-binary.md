# 0112: Swift target uses beside Ting's, and an unreadable Cargo binary

- **Date:** 2026-12-18
- **Decided by:** Designer-Jin, on Coord-cli's questions (#11747, from Kong's check of cli ab745f68) and runners'
  (#11748), taking their recommendations.

## What changed

- **Rule 9.15, level.** Where Ting is sure of files of a Swift test file's own zone, those files decide its level as
  rule 9.14 says. The target's dependency gives the zone level only where Ting is sure of none.
- **Rule 9.15, names.** A name-only use that the target's dependency also makes sure is shown once in the pair lines,
  as sure, and not apart. "The same use" means the same test file and a file of a zone its target depends on.
- **Rule 11.11.** A Cargo test binary whose listing is unknown stands for its test target. It is shown by the
  target's source file, and the call would pick it when any file the target is built from changes.

## Why

- **A dependency names no file (ADR 0105).** It can say that the test reaches a zone, but not how much of it. Where
  Ting names files, they are the finer measure.
- **Rule 9.11 sets apart uses that are only name-bound.** A use the build makes sure is not one of them, and showing
  it twice would count it twice.
- **No test of the binary could be listed or placed.** Its tests are its target's as a whole, as rule 7.5 says for a
  test Jin cannot place. The target's source file is what a user can act on, and what placement already uses. A
  narrower trigger would let a change elsewhere in the target pass without the call ending as rule 11.6 says.

## What it costs

Nothing new. Until runners build it, one unreadable binary still makes its whole root unlistable
(`cjin-runner-cargo/src/runner_for_cargo.rs:30`).
