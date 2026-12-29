# 0333: tests-for reads the newest listing's roles

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-cli (#42887) and Coord-core (#42903). Bob may overturn it.

## What changed

- **Rule 9.26:** whether a test is written in product code is read from the roles kept with the newest listing of its
  file's root (rule 15.11), with no check of what changed since, as for its placement. Where that newest listing
  failed or kept no roles, an older listing does not stand in: the file's tests are left out and counted with the
  tests whose files are not known.

## Why

9.26 already kept a placement past a change and said only `tests-for` does so, while 3.12 lets `prove` answer only
from a listing stale in a declaration line. But it read written-in-product-code "from the newest listing that answers
for that file", and "answers" read as the freshness check `prove` uses. The roles go with the placement they were
listed with, so they are read the same way.

An older clean listing's roles behind a newer failed one describe a state the root has since moved past, and a failed
listing says nothing of which files are test files (rule 11.6). Leaving those tests out and counting them is what
9.26 already does for a test whose file is not known.

## What it costs

After a root's listing fails, `tests-for` leaves its tests out until a listing of that root ends well.
