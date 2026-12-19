# 0102: Use the time left under a bound

- **Date:** 2026-12-18
- **Decided by:** the owner, from the nextest study he commissioned. Astra 6.3 designed it and Fable 5.2 reviewed it over
  three rounds, ending with no disagreement, checked at Jin 4dcb5b7a (creator #11556; moot e46baa13). Designer-Jin
  wrote it into the spec.

## What changed

Rule 10.4 is replaced.
- **Under `--within`,** a file whose stored durations add up to more than the time left is passed over while another
  file that can run and fits is waiting. Before, the first file that did not fit ended the call. A test with no
  stored duration adds nothing.
- **When nothing fits,** the first launch of the call is still made if time remains; otherwise the work is left for
  the next call.
- **Unchanged:** one process per test file, the Cargo command-line exception (rule 10.9), and when a test runs alone.

## Why

One large estimate should not end a call that could still finish other files. The first launch, exclusive runs and
the order between children and parents stay as they were. At 4dcb5b7a `cjin-procedure/src/level.rs:158-163` checks
only the first file and `cjin-launch/src/schedule.rs:73-76` stops at the first launch it denies.

## What it costs

Jin looks further through the waiting files, and an estimate can still be wrong.
