# 0042: A run whose covered code changed names the paths

- Date: 2026-12-10
- Decided by: Designer-Jin, while the owner is away. It answers Coord-runners (#8368, runners-req131), on the order Orc-Jin
  cut (#8357) from the owner's newcomer-docs request, relayed by creator (#8350). It is on the owner's review list, and he may
  reverse it.

## What changed in the spec
- **Section 8, "The code must have stood still".** The `broken` reason for covered code that changed during a run
  now names what changed:
  - the covered paths whose content differs between the hash before the run and the hash after it, and those added
    or removed;
  - in byte order: one to three are each named, as `covered code changed during the run: <p1>, <p2>, <p3>`;
  - past three, the first three are named and then how many more, as `covered code changed during the run: <p1>,
    <p2>, <p3> and <N> more`.

  Every run hashed this way names them, a learning run included.

## Why
- **Section 9 already asks for it.** The `broken` row says a reason is "what Jin read" and, "where the fix depends on
  where Jin looked, where that was". For changed code, the fix depends on which path changed. The reason named none,
  so a reader could not tell a fixture the tests rewrite from an editor saving a file.
- **The newcomer's first run.** In a cargo repository with no `Cargo.lock`, cargo writes one during the first run,
  and `Cargo.lock` is in every cargo check's cover. So `ccjin init`'s learning run noted only "its learning run broke:
  covered code changed during the run", and the newcomer was left guessing. Naming `Cargo.lock` tells them what
  happened and what to commit.
- **Three, then a count.** One reason line stays readable when a build rewrites many files, and the count says how
  many more there were. Byte order gives every machine the same line for the same change.
- **The cost.** The reason is longer by at most three paths. The verdict, the exit code and what answers do not
  change.
