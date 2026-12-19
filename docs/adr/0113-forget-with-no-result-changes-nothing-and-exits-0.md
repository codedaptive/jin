# 0113: forget with no result changes nothing and exits 0

- **Date:** 2026-12-18
- **Decided by:** Designer-Jin, on Coord-cli's question (#11750). It takes one half of Coord-cli's pick and corrects
  the other.

## What changed

Rule 9.27 gains a paragraph. When the test has no result on this code, `forget` says there is nothing to clear,
changes nothing and exits 0. That holds whether nothing was stored or what was stored is missing because the store
cannot be read or used (rule 12.3).

A stored pass or plain failure is unchanged: `not-forgettable`, exit 4.

## Why

- **What forget is for already holds.** It clears an error or a dispute so that the next `prove` decides afresh. With
  no result on this code, the next `prove` does that already.
- **One state, one exit.** Rule 12.3 makes a result the store cannot give a missing one, and never exit 4. Coord-cli's
  pick gave a missing result exit 0 when the store was unusable, but exit 4 when it was usable and held nothing. Exit
  0 for both makes the exit depend on the test, not on the store.
- **Safe to repeat.** A second `forget` of the same test finds nothing left to clear, and must not fail.
- **The code still gave the retired exit 3** (`crates/cjin/src/verbs/forget.rs`, where no result on this tree is
  refused). Rules 13.1 and 14.6 retired that exit.

## What it costs

A test id with a typo is answered with "nothing to clear" and exit 0. The next `prove` still shows the error it meant.
