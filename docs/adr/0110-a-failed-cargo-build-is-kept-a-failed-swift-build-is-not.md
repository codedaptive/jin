# 0110: A failed Cargo build is kept, a failed Swift build is not

- **Date:** 2026-12-18
- **Decided by:** Designer-Jin, on Coord-cli's question (#11686) from cli's kept-listings lead.

## What changed

Rule 11.6's bullet on failed listings gains two lines.
- **A Cargo build that fails is kept** with the reads Jin traced, and answers only where every one of them is the
  same.
- **A Swift build that fails is never kept,** since SwiftPM builds untraced.

## Why

- **The rule was already there; which builds it covers was not said.** ADR 0096 keeps a failed listing only with the
  reads Jin saw it make. Keeping failed listings that still match was Orc-Jin's pick (#11288, ADR 0095), so a root
  whose build fails is not built again on every call that changes nothing.
- **Core kept none.** Its listing error carried no reads, and cli's acceptance rows had begun to pin "a build failure
  is never kept". For Cargo that is narrower than the rule, so those rows follow the rule again.
- **Cargo's builds are traced** (rule 11.8). A toolchain lies outside the repository and never makes a result stale
  (rule 8.1), so it does not make a kept failure stale either.
- **SwiftPM's are not** (rule 11.5), so a Swift build failure has no seen reads to key it on.

## What it costs

The listing error a runner returns must carry the reads of the build that failed. That is runner and core work.
