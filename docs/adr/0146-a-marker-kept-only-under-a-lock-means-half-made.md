# 0146: A marker kept only under a lock means half made

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin. It was first ruled in the answer to Orc-Jin's #12558 (#12560). Orc's #12721 and
  runners' #12706 asked for it in the spec.

## What changed

- **Rule 10.14** gains a paragraph about a marker file that is written, read and removed only while its writer holds
  a lock the system holds, such as `FILLING` in a folder being filled.
  - It needs no process id or start time.
  - A Jin holding the lock that finds it clears the marker and what was half made, then goes on.
  - A marker written or read without the lock stays a mark under the first paragraph, and needs both.

## Why

- **The lock paragraph (ADR 0125) covered only the lock file.** It said nothing of a second file kept beside it. So a
  reader of 10.14's first sentence would still ask `FILLING` for a process id.
- **Taking the lock is the check.** A Jin can only ever see the marker while it holds the lock, and holding the lock
  proves the writer is gone. So the marker can only mean half-made work, which ADR 0125 already says to remove.
- **Runners built it this way.** `daa9ac40` and its chain write and clear `FILLING` only under the folder's flock. A
  test kills a filler mid-fill, and the next run clears and refills.

## What it costs

None.
