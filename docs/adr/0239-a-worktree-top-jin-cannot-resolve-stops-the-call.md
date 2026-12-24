# 0239: a worktree top Jin cannot resolve stops the call

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin, answering Coord-core #25678 (#25681) for Orc #25605, where the spec was silent.

## What changed

- **Rule 4.25 covers the worktree's top folder.** A top that Jin cannot resolve to its real path is a worktree Jin
  cannot read.
- **A new tool fault.** The call stops with `worktree-unresolved`. The output names the folder and the error the
  system gave.
- **Met only at first need.** A verb meets the fault where it sets up the rows source, before any test launches.
  A verb that never matches reads never meets it.

## Why

- **The fallback dropped reads without a word.** Jin matches each read against the real path of the top. When it
  could not resolve the top, it matched against the given form instead. A read in another form, such as a Windows
  path in a different spelling, was then dropped.
- **A dropped read is a false green.** The run is stored as though it never read that file.
- **The widest cover does not save it.** Rule 11.5 takes a result to cover every tracked file. A dropped read of an
  untracked or outside path is still lost.
- **"Could not finish" is never a pass.** No slower path covers this case, so the call stops.
- **First need, as rule 15.2 does for the rows source.** A verb such as `forget` or `show` should not fail over
  something it never uses.

## What it costs

- **Some worktrees cannot run tests through Jin.** That includes a worktree opened through a substituted drive, a
  share or a link the system cannot resolve. The way out is to open the worktree by its real path.
- **Proven on Windows as well as macOS and Linux.** Resolving paths depends on the OS.
