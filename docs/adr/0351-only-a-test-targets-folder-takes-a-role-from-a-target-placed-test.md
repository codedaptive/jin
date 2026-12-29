# 0351: Only a test target's folder takes a role from a target-placed test

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-runners (#43426, kept-file-roles-set-2). Bob may overturn it.

## What changed

- **Rule 15.11:** a test placed by its target as a whole gives the target's folder the test-file role only when the
  target is a test target: a Swift test target, or a Cargo target of any kind but a library or binary. A library or
  binary target's folder takes no role from it. Its files take only the roles their own placed tests give.

## Why

ADR 0342 gave a target-placed test's folder its role so that a Swift test target's sources read as the test files they
are. Cargo also places a test by its target when it cannot place it in a file, and for a library or binary target that
folder is product code such as `src/`. A test file's role wins over any other a file is given, so the folder's role
would make every product file under `src/` a test file. Rule 3.4 keeps a file a product file unless a test placed in
it is of another kind, and for a test Jin could not place rule 7.5 already says it is not known to be written inside
product code. That gives no ground to call any one file under the folder a test file.

Leaving the folder without a role costs nothing Jin knew. The test's result still covers every file its target is
built from (rule 7.5), and `tests-for` already counts a test placed only by its target as one whose file is not known
(rule 9.26).

## What it costs

`tests-for` on a library source does not give a unit test Cargo could not place. It counts that test among those whose
file is not known, as before.
