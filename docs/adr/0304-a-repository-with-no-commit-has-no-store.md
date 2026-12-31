# 0304: A repository with no commit has no store

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-edges (#41397, for Orc's #41393). Bob may overturn it.

## What changed

- **Rule 12.1:** a repository with no commit yet has no store and no folder of the state folder, and Jin makes
  neither. `prove` (with or without `--plan`) and `init` end as the tool fault `no-commit`, met when Jin opens the
  repository. `forget` finds nothing to clear, and `proven` holds no node.
- **Rule 13.1:** the new tool fault `no-commit`, whose slower path is the repository's first commit.
- **Rule 12.1:** no commit yet means `HEAD` names a branch that does not exist yet. A `HEAD` naming an object git does
  not hold is the tool fault `git` when Jin opens the repository (Coord-edges #41410).
- **Rule 12.6:** a repository with no commit writes no call record. The record that named no commit, and the rules
  for matching one, are dropped: no call that opens a store can meet a `HEAD` without a commit.

## Why

Rule 12.1 names a repository's store and its build folder by its first commit, so that clones and worktrees share
one store. A repository with no commit has no such name. Naming a store some other way until the first commit would
split one repository's history across two stores, with nothing to carry results from one to the other.

Nothing is lost by waiting for the first commit. A receipt answers only at a commit (rule 6.3), and `prove` cannot
resolve a base with none (rule 15.13). `init` builds Cargo roots to list them, in the folder the first commit names.
So every call that writes, builds or resolves a base ends with one plain step: commit once. Before this rule a
`prove` there ended as `git`, which pointed at git rather than at the missing commit. A call that only reads finds
nothing stored and goes on, as with a shallow clone.

Git answers both an unborn `HEAD` and a `HEAD` naming an object it does not hold with the same failure. They differ
in what they mean. An unborn `HEAD` is a new repository, and committing fixes it. A `HEAD` naming a missing object
is damage: the history Jin would read the first commit from cannot be read, so the store cannot be named, and
committing is not the fix. That stays `git`. Since opening the repository fails for it, a call that opened a store
can never meet such a `HEAD` later, and 12.6's record naming no commit had no case left.

## What it costs

Edges answers the repository's id as absent only when `HEAD` names a branch that does not exist yet, and keeps a
`HEAD` naming a missing object a `git` fault at open. Cli meets that before it resolves a base or
opens a store, ends `prove` and `init` as `no-commit`, and lets `forget` and `proven` answer from an empty store
without opening one.
