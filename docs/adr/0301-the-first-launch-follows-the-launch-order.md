# 0301: The first launch follows the launch order

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Orc-Jin (#41303, first-launch-unit) and Coord-core (#41296). Bob may
  overturn it.

## What changed

- **Rule 10.4:** when no file fits the time left, the call's first launch goes to the first file not yet run in the
  launch order, the changed-first order the same rule sets out, whatever that file needs.
- **Rule 5.8:** "a changed file" cites rule 6.3, which sets what changed is measured against.

## Why

- **The first launch.** Rule 10.4 already says that any ordering by stored durations moves a file run only within its
  group, and that the tests of the change launch first. Giving the first launch to the file that needs least across
  the whole call could launch a test above the zones ahead of a test of the change. The first launch exists so that
  a tight bound still makes progress. The progress that matters most is on the change in hand. A file that needs
  less may still be first, where the order ranks it first inside its group.
- **5.8.** A reviewer read "changed" as "not covered now", which would make a matching receipt stop holding when
  Ting's reach dropped with no edit. Changed is measured against the zone's receipt (rule 6.3), so a node whose
  receipt matches has no changed file.

## What it costs

Core gives the first launch to the head of its launch order, the order its queue already pops in, in place of the
least-need pick. Nothing else waits on this.
