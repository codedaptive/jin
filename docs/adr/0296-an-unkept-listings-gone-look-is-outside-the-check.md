# 0296: An unkept listing's gone look is outside the check

- **Date:** 2026-12-27
- **Decided by:** Designer-Jin, answering Orc-Jin for Coord-core (#41022, #41036). Bob was away and may overturn it.

## What changed

- **The check deadline's row** (rule 10.13) frees the look for gone files and gone tests a listing makes when it was
  not kept because a file changed while it ran, as it already freed a failed listing's look.

## Why

Both looks are the same look: they ask only whether each file is there, so neither waits. When a listing is not kept,
the tests it leaves are its own tests and its root's stored ones less those whose files are gone. Cut short by the
check's 60 seconds, the look would name tests that no longer exist as left. One look keeps one rule.

## What it costs

Nothing new in code: core already reads the gone tests for such a listing inside the same look.
