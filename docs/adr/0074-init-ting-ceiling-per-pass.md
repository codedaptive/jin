# 0074: `init` says a ceiling of Ting calls for each pass of measuring

- **Date:** 2026-12-17
- **Decided by:** Designer-Jin, at Coord-cli's request (#10496). It follows reviews of wo-cli-185: Kong (sev 1) and
  the change reviewer (sev 2). The order came from creator #10411: `init` on a Python project exited 4 at 24 calls.

## What changed

Rule 9.18 now speaks of the ceiling that `init` already prints. Until now the ceiling was in an acceptance case
(trial 2, item 1) and in `crates/cjin/CONDITIONS.md:79`, but not in the spec.

- **The ceiling counts the measuring calls only.** `init` says it before its first measuring call and keeps to it.
  - Going past it is a fault in Jin: exit 4, nothing written.
  - Ting's list of test files and the runners' placing of listed tests come before it. They are left out, and they
    are batched like every call to Ting (rule 7.9).
- **One ceiling per pass.** When `init` places test files in the zones it drafts, it measures a second time.
  - That pass asks the first pass's questions again, and new questions only for the folders placement added.
  - It says its own ceiling before its first call.

## Why

- **Only measuring grows with the zones.** The calls before measuring do not depend on the map, so they are fixed in
  number. The ceiling exists to show that measuring is bounded by the repository's size (rule 9.18). `CONDITIONS.md`
  already said "the Ting calls after listing".
- **The second pass cannot be counted before the first.** Placement decides which folders a zone gains, and
  placement needs the first pass's answers. A single ceiling said before the first pass would either guess, and be
  broken as it was on that project, or be loose. A ceiling per pass, said once its questions are known, is exact.
- **Asking only the first pass's questions again loses uses.** When placement adds a folder wider than any the first
  pass asked about, the uses in it go unseen. So the second pass also asks about the added folders, and only those.

## What it costs

- **Two ceiling lines on a drafted map.** `init` prints two ceilings, one per pass, and no single total is said at the
  start.
