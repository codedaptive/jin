# 0268: A look judges a path by its kind

- **Date:** 2026-12-26
- **Decided by:** Designer-Jin, on Coord-core's read-regular-look preflight (#35846, question 1). Bob was away and may
  overturn it.

## What changed

- **Rule 4.25 gains a sentence.** Where Jin only looks whether a path is there (a stat row), the path is judged by its
  kind: a regular file whose bytes Jin may not read is still a file there. Only a path in a folder Jin may not search,
  or a special kind, is unreadable to a look.
- **15.10's look gives two answers:** the kind, and, for a regular file, whether Jin may read its bytes. A stat row
  takes the kind; the check for a denied read takes the second answer.

## Why

- **A look reads no bytes,** so whether the bytes may be read is not what it saw. A test that only checked a file was
  there saw it there, whatever its permissions. Recording it unreadable would make that test rerun at every call while
  the file stays unreadable, for nothing the test depends on.
- **Rule 4.25's unreadable is about what Jin cannot read.** For a look that is the folder above (no search) or a kind
  that could make Jin wait; for a read it is the bytes too.
- **The never-wait rule is untouched.** Learning the kind never waits, and a special kind is still unreadable
  everywhere.

## What it costs

Nothing for existing rows: a stat row of a regular file keeps `f` as before the look was built.
