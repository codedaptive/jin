# 0155: An unnamed stale file makes Ting not ready

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Orc-Jin's #12815 (decision stale-count-names, from edges #12785, severity 2 at
  `cjin-ting/src/reach/not_ready.rs:9`). It takes Orc's (a).

## What changed

- **Rule 7.7's sparse-folder bullet** names the three ways Ting can leave a stale or pending file unnamed. Each one
  makes Ting not ready:
  - a count that names no file;
  - a count larger than the files Ting names;
  - a list cut short with `+N more`.

## Why

- **The rule already gave its reason:** Jin cannot tell whether the folder holds a file Ting does not name. It
  spelled out only the first case, so the code checked that case and the cut-off list, but not a count above the
  names.
  - Take `3 files differ: skip.rs, other/a.rs` with both names left out by the sparse folder. Jin read that as ready,
    though the third file might be in the folder and stale.
- **One reason, one rule.** All three cases are the same unknown, and naming them together keeps the code's check as
  a single comparison: is every stale or pending file Ting counts named and passed over?

## What it costs

- A wide run where Ting's count and its names disagree.
