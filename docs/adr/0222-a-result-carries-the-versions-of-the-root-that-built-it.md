# 0222: a result carries the versions of the root that built it

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin (#24454), on Coord-runners' #24447 (runner-tool-versions). Both of Coord-runners'
  picks were taken.

## What changed

- **Rule 12.5, "Saving".** A result is saved with the versions of the root whose build made it. A package Jin builds
  from another listed root takes that root's versions, not those of the root that holds the package. For the removal
  of results made with older versions, a root's results are those saved with its versions.
- **Rule 12.5, "When".** A call that builds nothing for a root still asks nothing for it, with one exception. A call
  that learns a Cargo root's packages for its host (`cargo metadata --filter-platform`) asks `rustc -vV` from that
  root for the host, and builds nothing. That one answer serves the root for the whole call. If the root builds later
  in the same call, the answer is its version question and is not asked again.

## Why

- **The toolchain belongs to the root that built.** A root chooses its toolchain (`rust-toolchain.toml`), and Cargo
  resolves it where the build runs. A member's result was made by the build root's `rustc` and `cargo`, so those are
  its versions. Keyed to the holding root, the result carried no versions at all and was never removed when that
  toolchain moved on.
- **The host is a listing question.** `cargo metadata --filter-platform` needs the host, and only `rustc -vV` gives
  it. Refusing the ask would leave the dependency graph unfiltered, which differs from what the build resolves. The
  ask builds nothing, and its versions are saved only with results (rule 12.5), so a call that saves none keeps none.
  A `rustc` that cannot answer is `tool-failed`, as the fault table already says for the host question.

## What it costs

Runners keys a member's saved versions by its build root and asks the host once per call where metadata needs it.
`proven` and `tests-for` start no Cargo program (rules 9.7, 9.26), so they are unchanged.
