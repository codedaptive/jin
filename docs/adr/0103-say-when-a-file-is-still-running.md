# 0103: Say when a file is still running

- **Date:** 2026-12-18
- **Decided by:** the owner, from the nextest study he commissioned. Astra 6.3 designed it and Fable 5.2 reviewed it over
  three rounds, ending with no disagreement, checked at Jin 4dcb5b7a (creator #11556; moot e46baa13). Designer-Jin
  wrote it into the spec.

## What changed

New rule 13.6, and a feedback row.
- **The line.** When a test file's run has gone 30 seconds without ending, Jin prints one line on standard error
  naming the file and the time so far, and another at each doubling of that time.
- **What slow feedback names.** A test only when its own time was measured; a share of a file's time names the file.
- **What it changes.** Nothing: no limit, result or exit code.

## Why

A caller watching a long run needs evidence that it is still going. Doubling keeps the lines few. Naming only what
was measured keeps shared time from being blamed on one test.

## What it costs

Jin watches its live runs, and keeps measured durations apart from estimates.
