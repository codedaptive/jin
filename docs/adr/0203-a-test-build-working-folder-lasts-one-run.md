# 0203: A test build working folder lasts one run

- **Date:** 2026-12-20, landed 2026-12-22
- **Decided by:** Bob. On 2026-12-19 at about 22:30 he ruled that a test build's working copy does not outlive its
  run (creator #15066). On 2026-12-20 at about 03:20 (creator #15456) he chose, for Rust, "one test build per repo per
  base commit (11.10), each folder starts from a copy-on-write clone, no repo-wide lock; the working copy is removed
  when the run ends", and "not one literal shared folder with a repo lock"; for Swift, "the per-folder clone of the
  per-repo cache, removed after the run, plus one shared SwiftPM --cache-path". Designer-Jin wrote the text. It came
  from the disk Jin's builds took on alpha: 92 GB of working folders, one per request folder (Orc-Jin #14507,
  creator #14502), then 114 GB, and 52 GB of staged test programs (creator #15270). It was held with the other spec
  joins until Orc #21783 lifted the holds.

## What changed

- **Rule 11.10:**
  - Each run builds in a working folder of its own, cloned from the cache for its base commit. Before, each folder
    of the repository had one kept from call to call, and a run that found it held built in a second one. Under
    SwiftPM the run's folder stays where ADR 0197 put it (`.git/ccjin/<run>` of the checkout, then the fallbacks).
  - The working folder is removed when its run ends, however it ends, unless it becomes the cache for a base commit
    that has none. A working folder whose run is dead is removed by the next call.
  - Only a build that ended without error, in a run that was not stopped, becomes a cache. It is moved into place,
    not copied.
  - The test programs a run stages are kept in a folder of that run's own, beside the caches, and removed when the
    run ends.
  - The folders of a repository share one SwiftPM package cache (`--cache-path`).
  - On a doc build gap, Jin rebuilds the doc tests traced in the run's working folder and removes nothing the main
    build made (Orc-Jin #15431, Designer-Jin #15434).
- **Rule 2.8:** no `[limits] working_folders` setting. With each working folder removed at its run's end, there is
  nothing to bound. (The held text of 2026-12-19 first proposed one, with a 24-hour sweep; Bob's 2026-12-20 rule
  replaced it before it landed.)

## Why

- **The cache is the shared build.** The folders of a repository share what was compiled through the cache for each
  base commit. A clone of it costs almost nothing where the file system can clone. A working folder kept between calls
  held only what one folder built since, and that is what filled the disk.
- **No lock, no queue.** Under one shared build folder, every folder's build would wait on one lock, and two folders
  building the same package would overwrite each other's output. A working folder for each run needs neither.
- **A failed or stopped build never becomes the cache.** Every later run clones the cache, so a half build there
  would be in all of them.
- **Staged programs leave with their run.** They were shared by content hash across runs. A run removing its own
  copies at its end could remove one another live run was about to start (Designer-Jin #15277).

## What it costs

- **Each run builds again what changed since its base commit's cache.** A folder that runs twice with no change in
  between builds that change twice, where a kept working folder would have built it once.
- **The first run at a new base commit builds from the cache of an older one,** until a run at that commit makes its
  own cache.
