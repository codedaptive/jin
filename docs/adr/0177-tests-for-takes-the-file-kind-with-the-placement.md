# 0177: tests-for takes the file's kind with its placement

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Coord-runners' #13162 (`cjin-runner-cargo newest_place.rs:12`, `cjin verbs
  stored_place.rs:19`). It takes option (a) and extends ADR 0164.

## What changed

- **Rule 9.26.** What the newest listing says of a test's file comes with the placement `tests-for` takes from that
  listing, such as whether the test is written in product code. Neither needs the listing to still answer.

## Why

- **One listing answers both, so the two never disagree.** If the placement came from the newest listing and the
  kind from current rows, a placement past a change would have no kind. `tests-for` would then know where the test
  is but not what level that makes it (9.26: a test written in product code is of the lowest level).
- **ADR 0164's reason holds.** `tests-for` never lists, so the newest listing is the best answer it will have, for
  the file's kind as for its place. The declaration line is still read from the file as it is now, since that is a
  read of the file and not a placement.

## What it costs

None. The code already does it.
