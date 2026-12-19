# 0075: To `init`, a zone's test files are not its code

- **Date:** 2026-12-17
- **Decided by:** Designer-Jin, at Coord-cli's request (#10505), after Kong's check of wo-cli-188. It fixes creator's
  second dan-2x fault (#10474 (3), from #10464): two runs of `init` on the same tree gave different output.

## What changed

Rule 9.10 now says what counts as a zone's code in every measure `init` makes: the pair lines, merges (rule 9.11),
levels (rule 9.14) and placements (rule 9.15).

- **A zone's code is its files that are not test files.** A test file is a file in which a runner lists tests (rule
  3.3).
- **Using another zone's test file is not a use of that zone.**
- **A helper or fixture is not a test file** (rule 9.13), so using one is a use of its zone.
- **Helpers travel with their folder** (amended after Kong's check, Coord-cli #10507). Placing a test file never
  changes what another file is measured to use. Placing a folder whole (rule 9.16) can, through the helpers and
  fixtures it carries: from then on they are that zone's code.
  - Kong proposed that a helper in no zone block placing its folder whole. That would undo ruling 90: fixtures and
    helpers under a folder of tests stay with those tests (trial 4, item 5: `paths = ["dan", "tests"]` with helpers
    in `tests/__init__.py`).
  - The output still depends only on the input, because placement comes from the first pass, which no placement
    changes.
- **A zone's size counts all its files.** Rule 9.11 states the size of the zone a merge would make, and warns past a
  third of the repository's files. That size counts every file, test files included. Only the measure of use leaves
  test files out.

## Why

- **The output depended on the order of placement.** On dan-2x, a second run placed
  `tests/unit/test_landing_approval_store.py` in hooks, and the first run had not. `init` counted a zone's test files
  as its code. Once `test_shell_loop_guard.py` was placed in hooks, a loose test that used it measured as using hooks.
  What one file was measured to use changed with where another file had just been put. Rule 9.10 says the same input
  gives the same output.
- **A test file is not what other code is written against.** Rule 9.14 already speaks of a zone's source files. A
  test that borrows from another test file shares a test's helper, not the other zone's product code. A helper or
  fixture kept for sharing is a file of its zone, and using it is a use of that zone.

## What it costs

- **A test file that is used by others draws nobody in.** A function kept in a test file and imported by tests in
  other zones never ties those tests to its zone. Moving it to a helper file makes the use count.
