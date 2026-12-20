# 0196: Test build working folders are bounded

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Orc-Jin's #14507 and creator's #14502. On alpha, Jin's Cargo working folders
  reached 92 GB (46 folders of about 2 GB, one per request folder) and the disk reached 99%.

## What changed

- **Rule 11.10:** each call of the repository removes every test build working folder no call has used for 24 hours.
  Then, while the repository holds more than its limit, it removes the least recently used first. It never removes
  one another `cjin` holds, or the one the call uses.
- **Rule 2.8:** `[limits] working_folders` sets the limit. The default is 8.

## Why

- **Removing a working folder is cheap.** A working folder is a copy of the cache plus what its folder built since.
  A folder whose working folder is gone fills a new one from the cache and rebuilds only what changed.
- **Folders outlive their use.** Before, a working folder went only when its folder was gone. A finished request
  folder can stay on disk long after its work, so its working folder stayed too.
- **Both bounds are needed.** The idle limit clears what nobody uses. The count holds the total down on a busy day,
  when many folders are each used within 24 hours.
- **A count, not a size.** Counting folders is cheap. Measuring their size would walk every file in them on every call.

## What it costs

A folder idle for a day, or pushed out by newer ones, rebuilds what it built since the cache the next time it runs.
