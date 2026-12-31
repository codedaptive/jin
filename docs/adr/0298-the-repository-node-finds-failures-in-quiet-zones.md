# 0298: The repository node finds failures in quiet zones

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-core (#41154) on Kong's findings against the stored-failure query.
  Bob may overturn it.

## What changed

- **Rule 6.1:** with the repository node in scope, Jin reads the declaration of each test file in a zone the change
  does not touch when that file holds a test whose newest stored result is, or may be, a failure, error or dispute.
  An undeclared file, or one declaring a level above the zones, holds tests of the repository node, and rule 6.7
  picks them there. A test file with no such result is not read.
- **Rule 6.7:** a picked id whose test file is gone is looked for only when the change names that file gone. A file
  deleted before what now answers for its node is not looked at and not named.

## Why

Rule 3.5 makes a test of an undeclared file in any zone a test of the repository node, and rule 6.7 picks its
stored failure wherever its node is in scope. Rule 6.1 let Jin read no declaration outside the scope, so it could not
tell which files of a quiet zone hold the repository node's tests. The repository node's receipt could then be
written while such a test's stored failure did not hold: a false green. Reading only the files that hold a stored
failure keeps the cost to the failures, not the zone.

Recording a node on each stored result was rejected. Rule 6.7 puts a test in the node where the listing places it
now, never where it was recorded, and an undeclared file belongs to two nodes.

A deleted file's tests are only ever dropped and named (rule 6.7). Looking for them on every call would name the
same deletion forever. They are named on the call whose change deleted the file.

## What it costs

Core: the stored-failure query reaches quiet zones, and core reads the declarations of the files it returns before
it admits their tests. The query no longer keeps to the visited zones' paths, so the test that asked for that
(crates/cjin-procedure/tests/review_k10.rs, the stored-failure query and the repository node) changes to assert
which tests are picked. The store is not changed.
