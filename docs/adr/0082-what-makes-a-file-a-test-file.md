# 0082: What makes a file a test file, read from the listing

- **Date:** 2026-12-18
- **Decided by:** Designer-Jin, at Orc-Jin's request (#10835), after Kong's severity 1 finding on core's
  refused-one-fn (core #10829, commit 715582e0). The finding: the one rule that says whether a file is an undeclared
  test file had no spec text saying what it decides.

## What changed

Rule 3.4 said a test file is undeclared when the runner lists tests in it, it is not a product file, and it carries no
declaration. It now says how the runner's listing tells a test file from a product file, test by test:

- **A test written inside product code** leaves its file a product file (rule 3.8). Under Cargo, that is a doc test,
  or a unit test of a library or binary whose file is not a test module of its own (rule 3.11).
- **Any other test** makes its file a test file: a unit test in a test module of its own, a test of any other Cargo
  target (such as one under `tests/`), and every pytest or Swift test.
- **A file holding tests of both kinds** is a test file.
- **A file holding no test** is not a test file.

`prove`, `init` and `tests-for` answer by this one rule from the same listing.

## Why

- **The rule was in the code only.** Core's refused-one-fn made it one public rule, so that `prove` and the `init`
  and `tests-for` verbs call the same code. Its classes (a test file, a product file holding tests, no test) were
  nowhere in the spec, so a review could not check them.
- **Three answers had drifted apart.** `init --undeclared` and `prove` disagreed on Ting's files (creator #10470).
  `init` re-derived the rule with an extra clause that took Ting's listing of test files as a test file, which rule
  3.3 forbids (Coord-core #10637). One rule, read from the runner's listing, settles both.
- **The classes follow rules 3.8 and 3.11.** A test written inside product code runs and is never refused (rule 3.8),
  so its file cannot be an undeclared test file. A test module in a file of its own is a test file (rule 3.11). A doc
  test lives in a product file's documentation, so it is the first kind.
- **Both kinds in one file make a test file.** A file that holds a test written apart from product code needs its
  declaration, whatever else it holds. Treated as a product file, it would run that test at the lowest level (rule
  3.8) without the declaration that rule 3.1 asks of it.

## What it costs

- **A doc test never makes a test file.** A file holding only doc tests needs no declaration, and its tests run at
  the lowest level of their own file, as rule 3.8 says.
