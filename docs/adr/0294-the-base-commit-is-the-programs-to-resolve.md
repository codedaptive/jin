# 0294: The base commit is the program's to resolve

- **Date:** 2026-12-27
- **Decided by:** Designer-Jin, answering Orc-Jin for Coord-runners (#40928, #40929). Bob was away and may overturn it.

## What changed

- **Rule 15.13** is new: the program resolves the call's base to one commit, once, and gives it to every runner that
  keys a cache by it. A runner never resolves a revision. A base that names no commit is said once, by the program.

## Why

Each runner resolved the base on its own, so a call could key two caches by two answers, and each runner had its
own way to say a base was no commit. Rule 13.1 already decides that a given `--base` is `usage` and a default base
is `git`; only the program knows which one it has. So the program resolves it once and the runners take the commit.

## What it costs

The runners take the commit they are given (base-usage-recarry). The mapping from the repository's answer to a fault
lives with its only caller, the program, so runners gain no dependency on the repository interface.
