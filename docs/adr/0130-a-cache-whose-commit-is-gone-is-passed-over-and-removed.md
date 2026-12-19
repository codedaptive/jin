# 0130: A cache whose commit is not here is passed over

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Orc-Jin's #12416 (decision gc-cache-commit, from runners #12411). It takes Orc's
  option (c) and keeps (a)'s outcome.
- **Amended 2026-12-19,** on Orc-Jin's #12569 (decision gone-cache-which-folder). The cache is passed over and no
  longer removed. Orc recommended this.

## What changed

- **Rule 11.10, the cache and its key.** A cache whose commit this folder's repository does not hold is no ancestor
  of this run's base. Git may have collected the commit, or this clone may never have fetched it. Jin passes the cache
  over, and this is never a fault. It does not remove the cache: it leaves as the three most recent caches are kept.
  Jin learns that the commit is not here by asking git whether it exists, never from a failed ancestry check. Any
  other failure of git stays the fault `git`.

## Why

- **A stale cache is not a broken tool.** The commit's absence only means that this folder cannot use the cache. The
  run builds from an older cache or from nothing, and that build is what a run with no cache would do anyway. The 4:
  fault the code gave turned a routine `git gc` into a fault on every call, which house rule 3 forbids.
- **Ask whether the commit exists.** `git merge-base --is-ancestor` exits 128 for a missing commit, and also for a
  broken repository or an unreadable object store. Reading every 128 as "not an ancestor" would hide a real git fault.
  Asking whether the commit exists first separates the stale cache from the broken tool.
- **Never remove it (amended).** Clones of one repository share the state folder (12.1) but keep their own object
  stores. A commit that one clone lacks may be the base of another clone's runs. Removing the cache would cost that
  clone a full rebuild, and so would every clone that ever lacked the commit. Passing it over costs nothing. The
  three-cache rule already bounds the space.

## What it costs

One existence check for each cache Jin considers, at most three per workspace or package. A cache that no folder can
use any longer stays until three newer ones replace it.
