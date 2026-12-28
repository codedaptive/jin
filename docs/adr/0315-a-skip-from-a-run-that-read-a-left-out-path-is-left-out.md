# 0315: A skip from a run that read a left-out path is left out

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Orc-Jin (#41808, skip-reading-left-out, runners qyqstxns#2). Bob may
  overturn it.

## What changed

- **Rule 4.23:** its "It is counted" item says a skip from a run that read a path the sparse folder leaves out is not
  counted as skipped. The run says nothing about this code, so the skip is not stored and replaces no pass, and the
  test is left out and named once with the path it read.

## Why

Rule 4.9 already says a run that read a left-out path gives no result for any test it ran: each is left out, named
with the path, and counted as a test with no result. A skip is not a result, so whether 4.9 covered it was a fair
question. It does, for a plain reason: a pytest test often skips because an input it needs is absent (rule 4.23), and
in a sparse folder that absence may be the folder's doing, not the code's. Counting it as skipped would report the
folder as the test's own choice. Storing it would be worse: a stored skip replaces the passes stored for its code
(rule 4.23), so a folder's gap would erase a real pass.

## What it costs

Nothing beyond a row: the code already leaves the test out and stores no skip. Runners adds a `record_tests` row that
pins it.
