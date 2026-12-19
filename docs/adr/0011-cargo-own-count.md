# 0011: Cargo's own count settles a passing run

- Date: 2026-12-02
- Decided by: the owner (through creator, required: "never fail a whole run on a count mismatch when the summary says 0
  failed"). The wording is Designer-Jin's.

## What changed in the spec
- **Section 10.** New paragraph "Cargo's own count". When every libtest `test result:` count says 0 failed, a gap
  between those counts and the test lines read never makes the run `broken`. The counts are libtest's, the verdict
  comes from them and the exit code, and the reason names the gap. A gap where a count says a test failed still makes
  the run `broken`. A test line on which the test's own output follows its status is read as that status.
- **Section 10, the same day** (asked by Coord-runners, through Orc-Jin; decided by Designer-Jin). Where every count
  says 0 failed, no test is listed as failed: a line that reads as a failure, as `test <name> ... FAILED`, is not
  libtest's, so it gives its test no entry, and the reason names the line.

## Why
tessera's landing was held on receipt 673858738bf5aa70: libtest counted 289 passed and 0 failed, but the runner read
287. Two test lines carried a child process's output straight after `ok` (`... ok[CodeGraph builder] ...`), and the
reader took only a bare `ok`, so it lost them and called the whole run `broken`. A run that libtest counts with no
failure tells the code's state plainly; losing a passing test's line says nothing against the code. A gap that hides a
failure still answers nothing.

When every count says 0 failed, a line reading `FAILED` can only be a child's text. Listing its test as failed would
make a proven receipt contradict itself, and `--failed` would then pick a test that passed.
