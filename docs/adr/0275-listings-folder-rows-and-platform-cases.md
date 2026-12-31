# 0275: Listings of a root, folder rows, and platform cases

- **Date:** 2026-12-27
- **Decided by:** Designer-Jin, writing down answers given on 2026-12-27 to Orc-Jin, Coord-core, Coord-runners and
  Coord-edges (#37448, #37510, #37562, #37570, #37628, #37690, #37792, #37884, #37885, #37886, #37902, #37923, #37951). Bob was away
  and may overturn it.
- **Supersedes:** WAR-0095 lines 31-33, on where a listing carries the files it could not collect.

## What changed

- **Rule 4.25** says a read of a folder's names judges it by its names, while a look judges it by kind alone; a
  Windows device name a process opens is no read; and a root can hold readable and unreadable uncollected files.
- **Rule 7.7** says which parts a name in `notReadInTime` covers: a part above covers what is under it, on whole names.
- **Rule 11.1** says which files an untraced listing read: those its kept listing rests on.
- **Rule 11.5** says a launcher that only starts its interpreter is that interpreter.
- **Rule 11.6** says how a root with both kinds of uncollected file ends, and that a fault met before any launch is
  named before a picked file's exit-1 line.
- **Rule 11.10** says no Swift copy keeps the toolchain's module cache; a removal that fails while placing a cache is
  a feedback line and places no cache; the temporary place folder carries no `FILLING` marker.
- **Rule 12.2** says a folder a run listed has changed when its names did, and that the line for a run not kept names
  every test the run left to run, the first such run's when there are several.
- **Rule 15.2** promises one answer to what a root listing's walk passes over.
- **Rules 15.11 and 15.12** are new: a root's listing carries its uncollected files and is pending only when the root
  cannot be listed; runners give each feedback line once, in order.

## Why

Each answer was settled from the spec but took reading across rules, and two runners changes moved an interface
(a root's listing, the feedback lines) that section 15 did not yet promise.

## What it costs

Nothing new: every lane is already building to these answers.
