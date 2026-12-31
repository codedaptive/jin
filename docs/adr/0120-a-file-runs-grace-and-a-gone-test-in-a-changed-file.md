# 0120: A file run's 5 seconds to end, and a gone test in a changed file

- **Date:** 2026-12-18
- **Decided by:** Designer-Jin, on runners' three python-runner questions (#11986), taking runners' picks. The third
  needed no change: rule 4.23 already makes a skip at module level a skip.

## What changed

- **Rule 10.6 and the table in rule 10.13.** Some tools let a file run of several tests end itself at a test's
  limit or at the bound, as pytest's does. Such a run is given 5 seconds more to end and keep what finished. Past
  that, Jin stops it as rule 10.10 says.
- **Rule 6.8.** A picked id that no listing names now is gone whether or not its file changed. A run of the file in
  which the tool collects no test for the id, with nothing skipped (pytest's `no tests ran`), says the same as a
  listing. Nothing is stored for a gone id.

## Why

- **The 5 seconds was a number the spec did not hold.** The pytest runner already gives it
  (`cjin-runner-pytest/src/trace.rs`, `STOP_GRACE`). Rule 10.13 says every wait has a deadline and lists them. Rule
  10.3 already lets the bound be overrun by the time it takes to end what is running; this names that time for a
  run that ends itself. It lets the run hand over the results of the tests that finished before it ends.
- **"Did not change" read as a limit.** Rule 6.8 named the puzzling case, an id gone from a file that did not change.
  A test removed from a changed file is no less gone: this code has no such test. Storing an error for it would keep
  a result for a test that does not exist.
- **The run says what the listing would.** A run that collects nothing for the id, with no error and no skip, is the
  tool saying the test is not there.

## What it costs

Nothing new.
