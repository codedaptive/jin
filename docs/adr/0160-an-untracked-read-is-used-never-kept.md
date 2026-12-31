# 0160: An untracked read is used for its call and never kept

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Coord-runners' #12846 (untracked-r `e99f5174`, Orc #12833 items 3 to 7). It takes
  runners' five picks: 3(a), 4(a), 5(b), 6(a), 7(a).

## What changed

Rule 11.8 gains two paragraphs.
- **"Tracked" means in git's index,** one set everywhere: a package's files, a doc test's file, and build and test
  reads (3a).
- **A test, build or listing that read an untracked file**, outside the build-output and version-control paths 11.8
  sets aside, is used for its own call. Its verdict counts, and a failure stops.
  - Nothing that read the file is kept: no result, no build reads, no listing, and no receipt rests on it. That holds
    for the unit that read it and every unit built from it (4a, 6a).
  - The file is named once.
- **A stat of an untracked path is an input like any**, never an untracked read (5b).
- **A lock or toolchain file** is passed over as a pinned version (4.16) only while git tracks it, on disk or gone. An
  untracked one is an ordinary untracked read (7a).

## Why

- **A result says "these tests passed on this code"** (4.2), and the code is what git records. A result that rests on
  content git never recorded cannot be tied to the code, so it is never kept. 11.6 already said this for listings,
  and this applies the same reason to test runs and builds.
- **Refusing the run (today's code) or calling it a tool fault would stop work over a file not yet committed.** That
  is a false stop (house rule 3, 14.6). Running it and keeping nothing costs only a rerun until the file is tracked.
- **One "tracked" set.** Two sets let a file be an input in one place and untracked in another, which is the
  disagreement runners found between `cargo_graph.rs:88` and `provenance.rs:89`.
- **A stat sees only whether a path is there.** Naming `PATH` probes as untracked reads would make most listings
  unkeepable, and as an input a stat still makes the result stale when the path appears or goes.
- **The 4.16 pass-over is for the repository's own pinned versions.** An untracked lock file is not one.

## What it costs

- An agent proving work with new files not yet added to git gets the right verdicts but keeps nothing for those runs.
  Each call reruns them until the files are tracked. `git add` is enough; no commit is needed.
