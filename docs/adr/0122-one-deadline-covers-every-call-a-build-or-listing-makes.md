# 0122: One deadline covers every call a build or a listing makes

- **Date:** 2026-12-18
- **Decided by:** Designer-Jin, on runners' two questions (#12065). The first narrows runners' pick: instead of a new
  table row giving each call its own deadline, the calls share the deadline of the build or listing they belong to.
  The second needed no change: rule 2.8 already defines `[limits] build`, and the code must read it.

## What changed

Rule 10.6 gains two sentences:

- **One deadline.** One build or one listing has its one deadline for every call to its tool it makes, such as
  `cargo metadata`, `cargo clean`, `swift package describe` or `swift package dump-package`.
- **Learning what a root holds.** A call that learns what a root holds (its packages, its targets and their graph)
  belongs to that root's listing, wherever Jin makes it.

Past the deadline, the fault is the build's or the listing's (`build-timeout` or `listing-timeout`, rule 10.13).

## Why

- **Rule 2.8 already said so.** It calls `[limits] build` "the deadline for one build or one listing", and rule 10.6
  says a listing "may build". A deadline for each call would let one listing of three calls run three times its
  deadline before it ended.
- **No new reason word.** These calls are part of a build or a listing, so their faults are the ones that already
  name `[limits] build` as the slower path.
- **The constant.** Rules 2.8, 10.6 and 10.13 give `[limits] build` as the deadline and as the slower path of both
  faults. A constant of 6 minutes makes that slower path do nothing, so the code reads the setting, with 6 minutes
  as the default.

## What it costs

A listing whose calls each fit the deadline but together pass it ends as `listing-timeout`. The slower path is a
longer `[limits] build`.
