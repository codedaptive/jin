# 0162: An unknown level or zone in a call is a tool fault

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Orc-Jin's #12859 (decision unknown-level-ending, from core #12858, severity 2 at
  `cjin-procedure/src/scope.rs:61` and `:78`).

## What changed

- **13.1's `unknown-level` row** now covers any verb given a level that `levels` does not list, `--level` included.
  Before, it named only `new-test`.
  - It says that a test file declaring such a level is not this case, since 3.6 already covers that file.
- **13.1's `usage` row** covers a `--zone` naming a zone `jin.toml` does not declare.

## Why

- **The two lines test the call's own options, not a test file's declaration.** Line 61 is `--level`, and line 78 is
  `--zone`. Jin cannot go around a level or zone the caller named that does not exist, and that says nothing about the
  code. So it is a tool fault with exit 4.
- **The code already chose the reasons.** It builds both with the reason `usage`, and the exit 3 came from the legacy
  prefix 14.6 removed. Giving `--level` the existing word `unknown-level` names the kind more exactly: the same mistake
  `new-test` already reports with that word. A wrong `--zone` stays `usage`.
- **Orc's options did not fit.**
  - (a): exit 2 does not exist (9.1).
  - (b): it is right for a test file's declaration, but 3.6 already says it, and it is not what these lines do.

## What it costs

None.
