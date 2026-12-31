# 0179: tests-for is bounded like prove

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Orc-Jin's #13227 (cli #13221, sev 1; `tests_for.rs:65`). It takes option (a).

## What changed

- **Rule 9.26 has a new paragraph.**
  - `tests-for` checks its stored results against the folder within the same 60 seconds a call has under 10.13.
  - A placement needs no such check (ADR 0164).
  - Past the deadline, the tests not yet checked are left out and counted once, with the same command as the way to
    check them. The exit stays 0, and a `check-deadline` fault-log line is written.

## Why

- **Why not exempt it (b).** 10.9 says no size of repository breaks Jin. An unbounded check over a large store is
  exactly that break. `tests-for` is for other tools, which call it often and wait on it.
- **What it prints follows 12.3.** What Jin did not check is missing, and `tests-for` prints only results recorded
  on the file's current content. So a test it did not check is one it cannot vouch for: left out, and counted. It
  already counts tests whose files are not known the same way.
- **Part of the cost goes away.** `tests_for.rs:65` checks `rows_current` for placements. Under 0164 a placement
  stands without being current, so that check is not owed at all.

## What it costs

- On a large store, a `tests-for` that reaches its deadline gives a partial list and says so. The caller can repeat
  the command.
