# 0176: A legacy Cargo "ignored" error is a skip

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on core's #13146 (Kong sev 1 on membership-acceptance; `cjin-procedure
  tests/skipped.rs:105-110`, `cjin-rows skip_tests.rs:25-26`). It corrects Designer-Jin's #12702.

## What changed

- **Rule 4.23's bullet "An earlier Jin's error for a skip no longer answers"** now names the Cargo case. Such an
  error does not answer under 4.18:
  - a run of the one asked test whose summary reads `0 passed; 0 failed; 1 ignored`;
  - a file run whose own line for the test reads `ignored`.
- **An error whose output does not show the test itself was skipped** stays an error.

## Why

- **#12702 was wrong.** It told core to drop `cargo_ignored` (`skip.rs:47`) on the ground that "legacy rows read as
  errors and rerun, which is never wrong". They do not rerun. Under 4.18 a stored error answers before any selection
  and the call exits 1, so a test that never ran held the call as an error until someone ran `forget`. That is what
  4.23's bullet exists to prevent ("no `forget` is needed").
- **Cargo's "ignored" is a skip.** A test marked `#[ignore]` run without the option is not run, and Cargo reports it
  ignored. That is a skip mark in 4.23's own words. The older Jin stored an error only because the run held no pass.
- **Core's worry, kept.** Core's concern (#12670) was a real no-result error turned into a skip because a sibling
  was the ignored one. The text keeps that case an error. A lone run filters to exactly one test, so its one ignored
  test is the asked one. In a file run only the test's own line counts. Anything else stays an error.

## What it costs

- Core restores the skip reading of the legacy row, narrowed to these two shapes, and flips the rows that pin an
  error.
