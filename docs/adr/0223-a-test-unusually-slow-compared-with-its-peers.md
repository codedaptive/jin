# 0223: a test unusually slow compared with its peers

- **Date:** 2026-12-23
- **Decided by:** Bob, approving Director-Jin's revised recommendation for the question J-M15-SLOW (Director-Jin
  #24496). Written into the spec by Designer-Jin (#24509).

## What changed

- **Rule 13.7, new.** One advice line for a test unusually slow compared with its peers. A test qualifies when its
  time measured in the call is at least 5 seconds and at least 10 times the median of the other measured tests of
  its file in that call, with at least four tests of the file measured, the subject included. When only file times
  are known, the same rule applies to the files of one root, and the line names the file. The line gives the time,
  the peer median and the ratio, which is left out when the median is 0.
- **The feedback table** gains a row for it.

## Why

- **Surface outliers, nothing more.** A test far slower than the tests beside it is worth a look. Comparing it with
  its peers in the same call needs no model of the machine and claims nothing about how complex the test is.
- **What was left out, and why.** No correction for the machine's load and no line for time alone (an earlier draft
  had a 60-second trigger): either one flags tests that are slow everywhere, which is not an outlier. No Ting: the
  rule needs only what the call measured.
- **Advice only.** It changes no verdict, receipt, limit or exit code, so it can be revised as evidence comes in
  without touching what Jin proves.

## What it costs

One feedback line computed from the times the call already measures, with its rows. Nothing else changes.
