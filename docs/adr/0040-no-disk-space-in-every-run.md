# 0040: No disk space breaks a run of every kind

- Date: 2026-12-10
- Decided by: Designer-Jin, while the owner is away. It answers moot's report, relayed by creator (#8181) and Orc-Jin
  (#8182). It is on the owner's review list, and he may reverse it.

## What changed in the spec
- **Section 10, a new paragraph.** Every check's output is read for the operating system's own line for a full disk,
  beside its runner's phrases and its `broken_when`:
  - `No space left on device`;
  - for a full disk quota, `Disk quota exceeded` (`Disc quota exceeded` on macOS).

  A run that prints one is `broken`, whatever its kind and exit code.
- **Section 10, a `command`.** Its exit code is its verdict unless the run broke. A run that prints a `broken_when`
  phrase or a full disk's line has broken.
- **Section 9, the `broken` row.** "No disk space" now points to section 10 for how Jin reads it.

## Why
- **Section 9 already said it.** No disk space is the first cause in the `broken` row, and the row covers every run.
  Each runner read `No space left on device` as `broken`. A `command` check had no runner phrases to read, since its
  exit code was its verdict. So a `command` run that died writing to a full disk was recorded `failed`, and that
  receipt answered every later run on the same code. moot had two zones stuck this way, and one of them held a fix
  for develop.
- **The operating system's own words.** The line is the operating system's error message, not the tool's, so it reads
  the same under any tool. That lets Jin read it for a `command`, which has no runner to name it. macOS and Linux
  both print `No space left on device`. They spell the full quota differently, so the spec names both spellings.
- **A full quota is no disk space too.** It leaves the run no room to write, as a full disk does, and says nothing
  about the code.
- **The cost.** A test whose own output prints one of these lines makes its run `broken`. Its check then runs again
  on each call and never answers. That costs runs, never a false answer. A `failed` receipt left by a full disk
  answered every later run until the code changed.

## Added later the same day: Windows
- **Decided by:** Designer-Jin, while the owner is away, on Kong's findings relayed by Orc-Jin (#8190, #8215). It is on
  The owner's review list with the rest of this ADR.
- **What changed.** Section 10's list now names Windows' lines:
  - for a full disk, `There is not enough space on the disk` (`ERROR_DISK_FULL`, os error 112);
  - for a full storage quota, `The requested file operation failed because the storage quota was exceeded`
    (`ERROR_DISK_QUOTA_EXCEEDED`, os error 1295).

  Kong found that the list named only the lines macOS and Linux print, while ccjin ships for Windows too.
- **Why.** A full disk or quota on Windows says nothing about the code either, and Windows' messages are not the ones
  macOS and Linux print. Each phrase is the first sentence of Windows' message without its full stop, so it still
  matches when a tool adds the error number after it, as Rust's `(os error 112)` does. Error 1295's message goes on
  in further sentences, which are not part of the phrase.
- **Where the quota text comes from.** The table of Windows system error codes and their messages in Zig's standard
  library (`std/os/windows/win32error.zig`, Zig 0.16.0). The wording first offered for the finding, `The disk quota has been
  exceeded`, is not that error's message.

## What this does not decide
- **Running out of memory** (`Cannot allocate memory`). Section 9 does not list it, and a run can exhaust memory
  through the code's own fault. It is on the owner's review list. Until he rules, a check can name the line in its
  `broken_when`, and `ccjin run --fresh` runs a check even where a receipt would answer.
