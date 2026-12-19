# 0098: Jin's test builds are its own

- **Date:** 2026-12-18
- **Decided by:** the owner, 16:0x, refining R10 (creator #11461; Orc-Jin's reading in his 15:56 answer): "Jin keeps its OWN
  compiler caches for test binaries, for Rust and Swift, separate from the product binaries' build output: one per
  repo (and base), reused across request folders and proves, never written into a folder's target/ or .build/.
  Product builds and test builds never share or invalidate each other's cache." Designer-Jin wrote the rule. It
  amends rule 11.10 as ADR 0085 gave it.

## What changed

Rule 11.10 covers SwiftPM as well as Cargo, and moves where a test build happens.
- **Never the folder's build output.** A test build no longer writes into the folder's `target/` or `.build/`, or
  wherever the repository or the caller puts that output. Jin gives Cargo and SwiftPM a build folder of its own.
- **No shared compiler cache.** Every rustc wrapper, sccache among them, is cleared for a test build. Cargo runners
  already did this for their traced builds; the rule now says it.
- **A working folder for each folder.** Each clone, worktree or request folder has a test build folder of its own,
  for each Cargo workspace and each Swift package, in Jin's state folder. It is kept from call to call. One whose
  folder is gone is removed.
- **The cache, per base commit,** is kept for each workspace and package, three of each. It fills an empty working
  folder as before, and a run still never builds in it.
- **Under SwiftPM,** which Jin does not trace, a copy of the cache keeps what was built for a target only when the
  package's manifest and lock, the target's files and those of the targets it depends on are the same in this folder
  as at the cache's commit. Jin removes the rest before SwiftPM builds.

## Why

- **Product and test builds stop fighting.** Building tests in the folder's `target/` or `.build/` made a product
  build and a test build share one folder, so each could make the other rebuild. The owner's words rule it out.
- **Reuse across folders and calls.** The working folder keeps a folder's own builds between proves, and the cache
  carries a base's build into each new request folder.
- **A receipt stays true.** Cargo is checked by the store's traced inputs, as before. SwiftPM cannot be traced, so
  Jin uses the target graph and file contents it already knows: only what was built from files that are the same here
  is kept, so SwiftPM's file times can never let another folder's build stand for this one.

## What it costs

- Each live folder keeps a test build folder in Jin's state folder, as large as its `target/` or `.build/` was, until
  the folder is gone.
- A Swift change to a target that many targets depend on removes those targets from the copy, so they build again.
