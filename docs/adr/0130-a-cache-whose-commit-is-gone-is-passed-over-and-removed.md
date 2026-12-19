# 0130: A cache whose commit is gone is passed over and removed

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Orc-Jin's #12416 (decision gc-cache-commit, from runners #12411). It takes Orc's
  option (c) and keeps (a)'s outcome.

## What changed

- **Rule 11.10, the cache and its key.** A cache whose commit the repository no longer holds, because git collected
  it, is no commit's ancestor. Jin passes it over and removes it, and this is never a fault. Jin learns that the
  commit is gone by asking git whether it exists, never from a failed ancestry check. Any other failure of git stays
  the fault `git`.

## Why

- **A stale cache is not a broken tool.** The commit's absence only means that this cache can no longer be keyed.
  The run builds from an older cache or from nothing, and that build is what a run with no cache would do anyway. The
  4: fault the code gave turned a routine `git gc` into a fault on every call, which house rule 3 forbids.
- **Ask whether the commit exists.** `git merge-base --is-ancestor` exits 128 for a missing commit, and also for a
  broken repository or an unreadable object store. Reading every 128 as "not an ancestor" would hide a real git fault.
  Asking whether the commit exists first separates the stale cache from the broken tool.
- **Remove it once.** A cache that can never be chosen only takes space and is asked about on every call. Removing it
  follows the three-cache rule's own spirit.

## What it costs

One existence check for each cache Jin considers. There are at most three per workspace or package.
