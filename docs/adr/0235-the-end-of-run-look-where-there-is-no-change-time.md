# 0235: the end-of-run look where there is no change time

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin, answering Coord-core #25461 (#25462) for Orc #25445, where the spec was silent.

## What changed

- **Rule 12.2 names the margins.** A change dated less than 100 ms before the run started counts as made during the
  run. When the time is stamped in whole seconds, the margin is 2 seconds.
- **Rule 12.2 covers a system that gives no change time, such as Windows.** The look at the end of a run dates each
  file by when it was last modified. It also compares the file's bytes, read afresh, with the bytes Jin recorded for
  it before the run. The file has changed when any of these is true:
  - it was modified at or after the start, as the margin allows;
  - its bytes differ;
  - it cannot be dated or read.
- **A write report is unchanged.** A report of a write for a file with no change time still counts as a change.

## Why

- **Read literally, every Windows run was changed.** The old wording said that a file with no change time counts as
  changed. Applied to the end-of-run look, every Windows run would name a file changed, and no Windows run would ever
  be kept.
- **Each test catches what the other misses.**
  - The modified time alone misses a tool that sets that time back, which is why 12.2 prefers change time.
  - The bytes alone miss a file that was changed and then put back while the run read it.
- **The bytes are read from disk at the end.** A hash remembered earlier in the call cannot show what the file is
  now.
- **The margins were only in the code.** The spec should answer the question itself.

## What it costs

- **Hashing at the end of a run on Windows.** The look hashes the files a run read.
- **Possible rerun loops.** Should late write reports there keep runs from being kept, that is a finding to raise.
- **Proven on Windows.** The work depends on the OS, so its Windows part is proven on Windows.
