# 0261: An unreadable test file is named as unreadable, and an unreadable outside name counts as declared

- **Date:** 2026-12-26
- **Decided by:** Designer-Jin, on Coord-core's row-name-escape FINAL (#35512, questions 1 and 2). Bob was away and
  may overturn it.

## What changed

- **Rule 3.5 gains a sentence.** A test file Jin cannot read, its bytes or its name, still runs as an undeclared file,
  but the feedback names it as unreadable and never gives it the declaration line to add.
- **Rule 8.1 gains a sentence.** A stored outside path whose name Jin cannot read counts as declared and unreadable:
  no result or receipt that rests on it answers, and the test runs again.

## Why

- **Feedback must not report an unreadable file as something else** (rule 4.25). "Add this line" says Jin read the
  file and found no declaration; it read nothing, and the file may already declare a level.
- **Whether an outside path is declared is judged by its name.** Jin stores outside rows for undeclared paths too (a
  compiler or a utility a test started), so a stored row is not proof the path was declared. With a name it cannot
  read, Jin cannot tell, and the side that never answers falsely is to count it.
- **It heals.** The rerun writes the row again in rule 8.4's form, which reads back. Only a name that truly holds
  U+FFFD stays unreadable, and rule 8.4 already makes those rerun.

## What it costs

A result resting on an undeclared outside path with an unreadable stored name runs once more than it needs to.
