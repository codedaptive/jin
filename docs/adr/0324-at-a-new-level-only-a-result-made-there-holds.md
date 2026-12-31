# 0324: At a new level, only a result made there holds

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-core (#42355, after #42350 and ADR 0323). Bob may overturn it.

## What changed

- **Rule 3.12:** the check behind "where the store cannot judge that cover, the result does not hold" now has a name.
  At a level the file newly belongs to, a stored result holds only if it was made at that level. The level a result
  was made at is the one its file declared at the result's code. Any other result does not hold there, and the test
  runs there once.

## Why

3.12 judged a moved test's result against the wider cover of its new levels, but never said how the store tells
whether it can judge that. Once ADR 0323 took the declaration line out of the cover, a result made at a ZUT counted as
current at a level above the zones too, so the test ran nowhere. That lost the one run `holder_undeclared.rs:183` and
`:352` expect. I had told core the check existed (#42350) without looking. It did not.

The covers are not nested. A ZUT's result covers its own zone's files (4.10), a ZIT's covers the whole zone (4.11), and
a result above the zones covers its own file and each reached zone's interface (4.12). Each covers something another
does not, so a result made at one level cannot vouch for another. Comparing covers, or ordering levels from narrow to
wide, would be guessing. "Made at that level" is the one test the store can always answer. It needs no new stored
field: core already reads the file's declarations at the result's code (`declared_levels`).

## What it costs

After a test moves to a new level, it runs once at each new level, and only there. A level changes only when a
declaration changes, which is rare and is what the user asked for.
