# 0153: A wide restart, what `--plan` places, and what a wide run covers

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Orc-Jin's #12766 (decisions plan-places and wide-covered, from core #12758: two
  severity 2 findings at `cjin-procedure/src/prove.rs:148` and `:53`). It takes Orc's (a) for `--plan`, corrected,
  and Orc's (c) for the wide run, narrowed.

## What changed

- **Rule 7.8** gains two paragraphs.
  - **A wide restart.** When a question asked before the first launch finds Ting not ready after Jin began with Ting's
    picks, Jin goes wide from there.
    - It drops what it drew from Ting's answers: its picks, and any file it named under 11.9 by Ting's reach.
    - Every other fault and finding it met stands.
  - **`--plan`.** It places from kept listings and asks Ting the same placement questions `prove` would ask of them.
    Where a root has no kept listing, it says that root's tests are not yet known, and that `prove` decides after
    listing whether the run goes wide.
- **Rule 11.9's wide-run sentence is replaced.** In a wide run nothing stands in for Ting's reach when deciding
  whether a file is covered. Only a runner's roots, pytest's reach over Python files, and what stored results were
  built from or read cover a file. The zone a wide result covers decides staleness and selection only. A file outside
  every root that only Ting's reach would have covered is `no-runner`.

## Why

- **The finding at line 53.** A wide restart reset the report. It then counted a changed `.rs` file as covered,
  because the wide result's zone cover stood in for Ting's reach. So a `no-runner` fault met in the first attempt was
  lost, and the call could end 0.
  - 7.8 says a wide run proves what a picked run proves, over more tests. It must never prove less.
  - "Could not finish is never a pass."
  - Keeping only the faults that do not rest on Ting obeys "never some of each" (7.8). Redoing the 11.9 check without
    Ting lets the wide run find that fault again by its own rules.
- **The sentence I wrote in `11f1ce06` was the cause.** Zone cover is the right stand-in for what goes stale, since
  more stale only means more runs. It is the wrong stand-in for "some runner tests this file", because it claims more
  than Jin knows.
- **The edge this makes.** A file outside every root, reached only through Ting, is `no-runner` in a wide run but not
  in a picked one. That is rare: any file a test was built from is already in its stored rows. The fault's cause is
  where the file sits, and its slower path (the file's folder added to a runner's roots) needs no Ting. So 7.7, under
  which Ting's state never makes a fault, is not broken.
- **The finding at line 148: `--plan` should not overclaim.** Orc's (a) would say "would go wide" whenever a root has
  no kept listing. That is every fresh store, and it would be wrong most of the time. `--plan` can ask only what it
  can ask without building (9.4, 9.5). Where it asks the same questions, it decides the same way, and where it cannot
  ask, it says so.

## What it costs

- A rare `no-runner` in a wide run, for a file only Ting's reach would have covered.
- `--plan` on a fresh store cannot say whether the run will go wide.
