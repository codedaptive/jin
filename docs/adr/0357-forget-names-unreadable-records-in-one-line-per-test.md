# 0357: forget names unreadable records in one line per test

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering Coord-cli (#43806, forget-named-once). Bob may overturn it.

## What changed

- **Rule 9.27:** `forget` prints one line per test for the records it cannot read, not one per key. The line gives
  the reasons of every record of the test it cannot read, under every key, in the order rule 12.3 names them, joined
  by `; `. A record gives its own reasons, so two records with the same reason give it twice. Only within one record
  is a reason given once. Neither a record's code nor its key is printed.

## Why

The line names the test, never the key. So one line per key printed the same line twice for a test with an
unreadable record under each of two keys (`cjin/tests/rit/json/forget.rs:902`). The reader cannot tell that from a
record named twice, which rule 12.3's "each call says it once" forbids. Removing the duplicate lines by their text
would instead hide a record. One line per test, in the same form as `prove`'s row, names every record once and
reads the same in both verbs. Dropping a reason another record also gives would hide that the second record exists,
so the reasons are given one group per record.

## What it costs

cli's forget line changes from one per key to one per test, and the :902 test expects
`(unknown outcome; unknown outcome)`.
