# 0106: tests-for asks nothing and runs nothing

- **Date:** 2026-12-18
- **Decided by:** Designer-Jin, on Coord-cli's two questions (#11570), taking both of its recommendations.

## What changed

Rule 9.26 gains a paragraph.
- **Nothing is asked or started.** `tests-for` asks Ting nothing and starts no program, the build tool included.
- **Where a test's file comes from.** What Jin has stored. Its declaration is read as `prove` reads it.
- **A test whose file is not stored** is left out and counted once. One placed only by its test target is such a
  test.

## Why

- **Rule 7.7 already said `tests-for` asks Ting nothing.** cli had begun asking Ting's test list to find each test's
  level, so a missing Ting gave exit 4.
- **The declaration line needs no Ting.** Rule 7.2 keeps Ting's state from deciding which file declares which level.
  Reading the file's own `codechi:test` line meets that.
  - It must be the reader `prove` uses, not a second copy (house design rule 1).
  - When the declaration library of rule 7.1 lands, both move to it together.
- **"Runs nothing" rules out the build tool.** Finding a test's file can run `cargo metadata`
  (`cjin-runner-cargo/src/source.rs:93-98`). A target-wide placement is never kept, so a test placed only by its
  target has no stored file. Its level could only come from asking the build, so it is left out and counted. The
  JSON fields of 9.26 are then never empty or null.

## What it costs

`tests-for` can miss tests that `prove` would place, until a `prove` stores their files. The count says how many.
