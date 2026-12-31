# 0292: A stored failure is picked where its test is listed now

- **Date:** 2026-12-27
- **Decided by:** Designer-Jin, answering Orc-Jin for Coord-core (#40878, #40879). Bob was away and may overturn it.

## What changed

- **Rule 6.7** says which node picks a test for its stored failure, error or dispute: the one whose files the
  listing that answers for this code places it in now. A test listed only in another node's files at the asked level
  is not picked here, and this node's receipt does not wait on it. A test in an undeclared test file belongs where
  rule 3.5 places it. A test no listing places stays with the node of its stored result.

## Why

A test that moved to another zone kept its stored failure under the old zone. The old zone picked it, could not run
it as its own, and held its receipt for a test it no longer owns. Reading the stored placement instead of the listing
would judge where the test was, not where it is. An undeclared test file's tests already belong where rule 3.5 says;
counting them for every zone let one zone take another zone's test, and counting them for none left them running
nowhere.

## What it costs

Core's listed-elsewhere skip reads the live listing and counts an undeclared placement only where rule 3.5 places
it. That code is in the hc-owners carry.
