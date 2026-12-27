# 0280: Gone files on a root with uncollected files

- **Date:** 2026-12-27
- **Decided by:** Designer-Jin, answering Orc-Jin and Coord-core (#38372). Bob was away and may overturn it.

## What changed

- **Rule 11.6** gives a root that lists with uncollected files the look for gone files that a failed listing gets,
  for the tests of those files only, each named beside its file's own line; the exit is unchanged.

## Why

Rule 6.8 sends a test whose source is gone to 11.6 to be named. Under pytest that test's file now fails to import
and is an uncollected file, so its root lists and the look, made only for a failed listing, never ran.

## What it costs

Core runs the look for a listing with uncollected files; it asks only whether each recorded file is there.
