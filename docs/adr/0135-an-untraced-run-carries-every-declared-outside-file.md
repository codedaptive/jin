# 0135: An untraced run carries every declared outside file

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Orc-Jin's #12515 (decision untraced-declared-outside-scope, from runners #12443
  and #12454). This sets aside Orc's choice in #12457, which was to keep only built-from files.

## What changed

- **New rule 8.5.** It says which declared `outside` files a result carries.
  - A traced run carries the files it was seen to read and the files its build is made from.
  - A run Jin does not trace carries every declared `outside` file. So a change to any of them makes the result stale,
    and a change to any of them during the run is a change under 12.2.

## Why

- **Unseen is not unread.** For a traced run, a declared file the test did not read is one Jin saw it not read. For an
  untraced run Jin saw nothing, so "the build is not made from it" says nothing about whether the test opened it at
  run time. A Swift test that reads a declared config file at run time would keep answering after that file changed.
- **The declaration is the repository saying the bytes count (8.2).** When Jin cannot tell which tests read a
  declared file, treating it as read by all of them errs on the side of running, as ADRs 0131 and 0133 do for what Jin
  cannot see.
- **The cost is small.** Declared outside files are few (ADR 0127). Core exposes the declared entries through one
  function, the same walk that 8.4 uses.

## What it costs

An untraced test reruns whenever any declared outside file changes, including one it never reads. Repositories that
use Swift with declared outside files pay that cost.
