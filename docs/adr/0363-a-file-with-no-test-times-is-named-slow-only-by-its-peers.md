# 0363: A file with no test times is named slow only by its peers

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering Orc-Jin (#43938, a Kong point on core's unmeasured-duration part 1). Bob
  may overturn it.

## What changed

- **Rule 13.6:** "A share of a file's time names the file" becomes: where the tests of a file run have no time of
  their own, only the file can be named slow, by rule 13.7's rule for a file's time and its line, never one of its
  tests.

## Why

Since ADR 0361 a file's time is never shared among its tests, so "a share" no longer describes anything. The old
sentence also read as if it called for a slow line of its own for the file. Designer #43900 settled that no such
line exists: 13.7 already judges a file by the other files of its root and has a line for it.

## What it costs

Nothing to build: the text now says what core already builds.
