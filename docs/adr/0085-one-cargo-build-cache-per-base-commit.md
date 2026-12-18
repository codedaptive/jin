# 0085: One Cargo build cache per repository and base commit

- **Date:** 2026-12-18
- **Decided by:** Bob, as required work R10 of the work-flow review
  (`~/dev_docs/code-chi.ai/work/REVIEW-work-flow-2026-12-18.md`), passed on by Jin's creator (#11028). Orc-Jin asked
  for the spec text (#11035). Designer-Jin wrote rule 11.10 and settled its details, listed below.

## What changed

Rule 11.10 is new. The folders of one repository on a machine share their Cargo builds.

- **The cache.** Jin keeps one Cargo build folder per base commit in the repository's folder of the state folder.
  The base commit is the commit `--base` resolves to. A run with no cache for its base uses the cache of the newest
  ancestor of its base that has one.
- **Where a run builds** is unchanged: the build folder Cargo names, or a folder of Jin's own when another `cjin`
  holds that one. When that folder is missing or empty, Jin fills it first with a copy of the cache, cloned where the
  file system can clone.
- **What a run may write.** A run never builds in a cache or changes one. When its build ends without error and its
  base has no cache, Jin copies its build folder into place as that base's cache, whole or not at all. Jin keeps the
  three caches made most recently and removes older ones.
- **How a receipt stays true.** A unit Cargo did not compile in this run is used only when the store holds what it was
  built from, traced when it was compiled, and all of those files have the same content here now. Otherwise Jin has
  Cargo build that package again, traced. What a unit was built from is kept as repository paths and their content.
  So a unit from the cache counts exactly as one built in this folder.

## Why

- **Cold builds were the largest cost in the queue.** Every request folder compiled Rust from nothing inside its
  slot: Dan's zit took 46 minutes at the median, and Ting's zut 35 to 60 minutes. With 8 slots, a queue 33 deep was a
  wait of 3 to 4 hours (the review, R10: "the largest throughput gain").
- **One shared build folder would make runs wait.** Cargo locks its build folder, and Jin never waits for another
  `cjin` (rule 10.8). So each run builds in a folder of its own, and shares only what it starts from.
- **The cache can be trusted because nothing in it is trusted.** Cargo decides a unit is up to date by file times. A
  copied folder breaks that: a source with an older time but different content would look up to date. Jin already
  refused to take Cargo's word inside one folder. It used a unit Cargo did not rebuild only when the store held that
  unit's traced inputs and their content still matched, and otherwise had Cargo build it again. Rule 11.10 says this
  in so many words, and widens it to units another folder compiled. The store already serves every folder of the
  repository (rule 12.1).
- **Why any finished build may fill a cache, not only a clean one.** A build in a request folder holds units compiled
  from the request's changes. Another folder at the same base finds those units' inputs differ, and Cargo builds
  them again there. That costs only the changed packages, and it needs no clean checkout of the base. A clean build
  of the base, made first, fills the cache just as well. It is the best warm start, and it needs nothing more from
  Jin.
- **Why the newest ancestor's cache.** The base moves with every landing. A cache from a commit just before it holds
  almost every unit, and its correctness does not depend on the key, so the key only decides how warm a run starts.

## What it costs

- **Space.** Up to three Cargo build folders per repository in Jin's state folder, each the size of a full test
  build.
- **A copy per fresh folder.** Cloning is close to free on APFS. On a file system that cannot clone, the copy is a
  full copy, still far shorter than compiling.
- **Packages whose inputs differ build again.** So do packages the cache never held. A run starts warm, not finished.
- **What a unit was built from must not carry the building folder's paths.** Cargo's own dependency files can name
  the folder that built them. Wherever the runner reads them, the paths must be taken relative to that folder, or
  taken from the store.
- **Cargo only.** Swift's build folder is not covered.
