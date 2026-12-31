# 0227: a placement answer is judged name by name

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin, answering Coord-edges #24647 (#24651). Written into the spec at Kong's request (Orc
  #24775).

## What changed

- **Rule 7.7, the placement bullet.** A placement answer (where a test is declared, rule 7.5) is judged name by name:
  each name is placed, or cut short and unplaced.
  - A question for a single name cannot be split by folder, so it is not asked again. When Ting cuts it short, that
    name is cut short.
  - A name in a batch that the later questions' 60 seconds never reached is cut short too.
  - A name still cut short is never placed from what came back, and its tests run as tests Jin cannot place.

## Why

- **A partial answer must not place a test.** Placing a test from a cut list could tie it to fewer files than it
  has, and narrow what a change reruns. Leaving a name unplaced only widens the rerun, which is why a cut placement
  never makes Ting not ready.
- **No second ask that cannot help.** The rule asks a cut answer again split by folder. A single-name question has no
  folder to split by, so asking it again would return the same cut.

## What it costs

The tests of a name Ting cuts short run as tests Jin cannot place: they run whenever any file their target is built
from changes.
