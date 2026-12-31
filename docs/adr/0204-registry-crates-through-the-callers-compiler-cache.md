# 0204: Registry and git-source crates go through the caller's compiler cache

- **Date:** 2026-12-20, landed 2026-12-22
- **Decided by:** Bob, 2026-12-20 at about 03:20 (creator #15456): "sccache for registry and git-source crates in test
  builds: yes; Designer writes the 11.10 change; repo crates still compile under trace." Designer-Jin proposed it
  (#15039) when creator asked why Jin clears sccache (creator #15031). It was held with the other spec joins until
  Orc #21783 lifted the holds.

## What changed

- **Rule 11.10:** a package from a registry or a git source is compiled through the rustc wrapper the caller set
  (`RUSTC_WRAPPER` or `CARGO_BUILD_RUSTC_WRAPPER`), such as sccache. Every package whose source is in the repository is
  still compiled by the compiler itself, under trace, with no wrapper. Before, Jin cleared every rustc wrapper for
  every package.

## Why

- **Why the repository's own packages never use it.** sccache compiles in its own server, outside the process tree
  Jin traces, and a cache hit runs no compile at all. Either way Jin records no inputs for the unit, so a pass could
  answer for code that changed.
- **Why registry and git-source crates may.** Jin never traces them (rule 11.8): a registry crate is fixed by its
  version in `Cargo.lock`. A compiler cache therefore hides nothing Jin would have seen. Those crates are most of a
  cold build's time.

## What it costs

- **Two ways to compile in one build.** The runner has to tell a package's source apart and route only the outside
  ones through the wrapper. A package routed wrongly is a repository package compiled unseen, so the runner's rows
  must prove that no package whose source is in the repository ever goes through the wrapper.
