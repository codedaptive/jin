# 0249: the Cargo chain is bounded as Cargo reads it

- **Date:** 2026-12-24
- **Decided by:** Designer-Jin, answering Orc-Jin (#28237), from Coord-runners' question (#28234). Bob was away; this
  follows rule 4.13's own words, and he may overturn it.

## What changed

- **Rule 4.13, manifests.** A Cargo unit is built from the `Cargo.toml` of each folder from its package up to the
  repository's top. ADR 0199 had set the bound at the workspace top.
- **Rule 4.13, configuration.** The configuration files are `.cargo/config.toml` and `.cargo/config` in the folder
  Cargo is started in and in every folder above it, and in Cargo's home. The earlier text said "up the same chain",
  meaning from the package to the workspace top.
- **Unchanged.** Inside the repository a file counts where git tracks it. Above the repository's top a file counts
  only when it is declared `outside`. A result that lacks a row of its chain is older than that kind of input.

## Why

- **The governing words were already "every Cargo configuration file Cargo read for the build".** The gloss "up the
  same chain" did not match them. Cargo looks for its configuration from the folder it is started in, not from the
  package.
- **A workspace-top bound misses a manifest Cargo reads.** For a package in no workspace, Cargo reads every manifest
  above it while looking for one. Missing a file that decides how the compiler is called would let a stale pass
  answer, which rule 4.13 exists to prevent.
- **Runners already records the chain to the repository's top** (`crates/cjin-runner-cargo/src/build_level_rows.rs`).
  The spec now says what is built. The rows above the workspace top cost only a rerun when one of those manifests
  changes, which is rare.

## What it costs

- **Code:** nothing, as long as Cargo is started at the repository's top, where runners starts the configuration
  chain (`build_level_rows.rs:18`). If a build starts Cargo in another folder, the chain must start from that folder.
  Runners confirms which.
- **Reruns:** a change to a manifest above a workspace's top reruns that workspace's tests.
