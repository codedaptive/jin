# 0266: A setting for each tool fault a rule causes

- **Date:** 2026-12-26
- **Decided by:** Bob's override policy for Code Chi tools (creator #27389); scope approved by creator for Bob
  (#35753), answering the question J-OVERRIDES with option (a), built after M18. Written by Designer-Jin (#35758).

## What changed

- **Rule 13.1 gains a paragraph above the tool-fault table.** Every tool fault whose cause is a rule of Jin's, not a
  failure, has one setting that overrides it, named in its slower path, with a default that keeps the rule. An
  override either completes the work or keeps what was done and still ends as the fault. Work that could not finish is
  never a pass.

## Why

- **The policy asks for a way past each blocker** (#27389), with the defaults kept and the setting named where the
  fault is met.
- **One setting per rule, never a blanket switch,** so turning one blocker off never hides another.
- **"Could not finish is never a pass" never bends** (`product.md`), so a keeps-only override still ends as its fault.

## What it costs

Building waits until M18 is done. The order follows the priorities in the designer's report
(`ledger/reports/J-OVERRIDES.md`): the not-ready naming and the deadline keys first. Four blockers meet a product rule
that never bends (C2, C3, C5, C6 in that report) and stay without a setting unless Bob makes an exception. Until the
settings are built, a fault's slower path names the existing route.
