# 0157: `--plan` meets `no-runner`, and a listing whose trace lost reads is not kept

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Orc-Jin's #12822 (decision partb-and-liveset, from core #12787 and edges #12788),
  items 1 and 4.

## What changed

- **Rule 9.4** names `no-runner` as one of `--plan`'s own tool faults. 11.9 decides it from what is known before
  anything is built, so `--plan` meets it as `prove` does and exits 4.
- **Rule 11.6** treats a listing whose trace lost reads or missed a program (11.5) as it treats one that read an
  untracked file.
  - It is used for its own call and never kept.
  - It is never a failed listing.
  - The program is named, and the next call lists afresh.

## Why

- **9.4 and 11.9 seemed to disagree.** 9.4 says `--plan` exits 4 only for its own tool fault. 11.9 says `--plan` ends
  as `no-runner`. Both hold: an uncovered file is found by `--plan`'s own work, not foreseen from a run.
- **A listing whose trace lost reads did not fail.** Its tests are real, so this call uses it (11.5: a tracer fault
  never holds work back). But a kept listing answers only where every file it read is unchanged (11.6), and Jin does
  not know every file this one read. Keeping it could let a later call answer from a stale listing. Not keeping it
  costs one listing next call. Core's `runner_for_cargo.rs:39-51` already does this, and its comment's citation of ADR
  0114, which is about builds and traces, gives way to this rule.

## What it costs

- One fresh listing in the next call after a tracer fault in a listing.
