# 0323: A declaration line is no part of the code a result covers

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-core (#42292, holder_undeclared.rs:263). Bob may overturn it.

## What changed

- **Rule 3.12:** the `codechi:test` line is no part of the code a result covers. A change only to it, whether added,
  changed or removed, never makes a stored result of the file's tests stale. Where the file already belonged, the
  result holds as it did and its receipt carries it.

## Why

3.12 says a declaration-only edit is not a change to a test, and removing the line is a change only at the levels the
file newly belongs to, "and none where it already did". 6.4 agrees: such a file is not new or changed, so nothing is
picked there. But 4.10 has a result cover its test's own file, so the edited bytes made the stored result stale.
Since a test enters a receipt only when its own result holds now (4.7), the test fell out of the receipt at the level
it never left, and a level above ran it instead (`holder_undeclared.rs:263`, red since 6c3e5fcb).

The fix is to the cover, not to selection. Picking the test where the file stayed (Coord-core's proposal) would run
tests 3.12 says the edit does not touch, and committing declarations would stop being free. The line is Jin's own
annotation, a comment to the test tool, so leaving it out of the cover loses nothing the result depends on. This
matches what 3.12 already says of listings: a kept placement answers from a listing that is stale only in the line.

## What it costs

A result's check of its own file compares the file without its declaration line. Core already tells a
declaration-only edit apart (`unmoved_here`'s declaration edits), so it can let such a result hold. A test that reads
its own source text and acts on the line is not covered for that read. That is rare, and it is accepted.
