# 0154: The version question is the presence check

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Coord-runners' #12794 item 2 (stack-red-cargo, Orc #12792). It amends ADR 0152's
  "no answer is never a fault".

## What changed

- **Rule 12.5's "When" bullet.** Cargo and Swift ask their version question before the build, from the runner's
  root, so the root's toolchain choice applies.
- **Rule 12.5's "No answer" bullet** now separates two cases.
  - A tool that cannot be started or cannot answer at all is `tool-failed` for that root (13.1). That covers a rustup
    shim naming a toolchain that is not installed. It is never a failed build, and the build is not tried.
  - An answer Jin cannot read versions from stays no fault.

## Why

- **Runners' finding.** A rustup shim that exits 1 because its toolchain is missing reads as a failed build (exit 1).
  That is a stop, which says the code is wrong when nothing about the code is wrong: the false stop house rule 3
  forbids. Only the shim's text tells the two cases apart, and reading text is not how Jin decides.
- **13.1 already has the reason.** `tool-failed` covers a tool that cannot answer a question asked before any build.
  ADR 0152 had just added that question, a `cargo -V` or `swift --version` once per call. Asking it before the build,
  from the root, makes it the presence check at no extra cost. Runners' fear of one more process per call does not
  apply.
- **ADR 0152's "never a fault" was too broad.** It was meant for versions Jin cannot parse. It is not meant for a tool
  that cannot run, which a build would meet a moment later as a false stop.

## What it costs

- None beyond ADR 0152's one question per call.
