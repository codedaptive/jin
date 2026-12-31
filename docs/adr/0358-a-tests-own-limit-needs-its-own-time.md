# 0358: A test's own limit needs its own time

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering Coord-runners (#43830, validation r91). Bob may overturn it; the question
  is with him.

## What changed

- **Rule 10.6:** a test went past its own limit only where its own time was measured. Where one process runs a
  file's tests and the tool gives no test's own time, as Cargo's harness does, the run has the test limit times its
  tests. A run that ends within that judges no test as past its own limit, and a share of its time is never a test's
  duration. A run that reaches it is stopped, its clear results stand, and each test with no clear result runs
  alone, where its own limit is judged.

## Why

Rule 10.6 gives each test of a file run its own limit. Rule 13.6 names a test slow only from its own measured time.
Both are Bob's. Under pytest they agree, since pytest times each test. Under Cargo, one process runs the file, and
the stable harness reports no test's start or duration. Until 770ec227 a silent test was stopped and blamed, which
is how r91's Rust case met 10.6. Rule 10.6 now forbids stopping a test for being silent. Writing a share of the
file's time as each test's duration broke 13.6 and wrongly named fast tests slow. The file's total is what the
runner already enforces (`cjin-execution/src/execute.rs:24`), and it was not written in the SPEC.

## What it costs

A Cargo test that runs past the test limit inside a file run that ends within its total is stored as its own result,
not as its error, and only the file is named slow. r91's Rust case changes to a run that reaches the total. The
alternative, a time for each Cargo test from a serial run (`--test-threads=1`, where the harness names each test as
it starts), costs every Cargo file its parallelism. That is with Bob.
