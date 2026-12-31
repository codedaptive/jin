# 0198: Left-out test targets, feedback globs, and a test file missing at run time

- **Date:** 2026-12-21
- **Decided by:** Designer-Jin, on core (#17284), Orc (#17287, #17484) and runners (#18391). Bob approved landing it on
  2026-12-21 (creator #19893).

## What changed

- **Rule 11.7:**
  - The line for Cargo test targets left out for `required-features` names every such target, and names a declared
    file under one of them as one that may be in it.
  - A target at the repository's top covers only the top's files.
  - Jin keeps which targets were left out with each listing. An older listing does not answer.
  - Only roots this call listed or answered from a current listing are counted. A failed root is named by its own
    failure.
- **Section 2, `[feedback]`:** in `programs` and `interfaces`, `*` matches any run of characters and `?` matches one
  character, over the whole name, case as written.
- **Rule 6.8 and 13.1:** a picked test file that is not there when its run starts is the new tool fault
  `test-file-missing` (exit 4). Its tests stay pending and nothing is stored.

## Why

- **A target count with no names** left a reader unable to tell whether their declared file was one of them.
- **A stale listing describes other code.** Borrowing its targets would print a fact this call does not know.
- **The globs were matched one way and described another.** Writing down the matching fixes what the code does.
- **A file that vanished between the listing and its run is not a gone test.** Jin dropped the gone ids before the
  run, so the file went during the call, or the run was pointed at the wrong place. Neither says anything about the
  code, so it is a tool fault, not a pass and not a dropped test.
