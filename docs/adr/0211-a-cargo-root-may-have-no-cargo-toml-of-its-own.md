# 0211: A Cargo root may have no Cargo.toml of its own

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin (#23354), answering Coord-runners #23348 on cli's sev 1 #23347. It makes ADR 0178 plain.

## What changed

- **Rule 11.7, the Cargo root.**
  - A folder of packages may have a `Cargo.toml` of its own (a workspace) or none, such as `crates` under a workspace
    `Cargo.toml` at the top. It stands for each package of that workspace inside it.
  - A folder with none is listed by asking Cargo, from that folder, which workspace it belongs to. Jin itself never
    looks above a root for a `Cargo.toml`.
  - `no-package` for Cargo means no package at the root and none inside it that its workspace lists. That includes
    the case where Cargo finds no workspace for the folder at all.
- **Rule 11.7, where cargo runs.** Jin runs `cargo` only at a root `jin.toml` lists or at a package such a root
  stands for. Cargo is never run at the workspace's own folder for the folder's sake.
- **The `no-package` row (section 13).** For Cargo, the row now reads "no package at it and none inside it that its
  workspace lists", where it used to read "no `Cargo.toml` at it".

## Why

- **The old text could be read two ways.** "A folder that holds packages its workspace lists" read to runners as the
  folder's own workspace, and to cli as the workspace the folder lies in. Runners built the first reading
  (zone/runners cargo-listed-root-only, from my #22714) and refused `roots = ["crates"]` as `no-package`. That breaks
  validation trial item 4 (`trial.rs:119-135`, r67), which proves exactly that layout, and rule 9.17.
- **ADR 0178 meant the second reading.** It was written so that a working `jin.toml` would not become a tool fault.
  A workspace at the top with its packages under `crates/` is the most common Rust layout.
- **Cargo's walk, not Jin's.** My #22714 removed Jin's own walk up the folders (the `workspace_of` and `packages.rs`
  walk), and that stays removed. Cargo already finds the workspace of any folder it is run from, as it does for every
  member package. So the root needs no climbing by Jin, and every cargo call still runs at a listed root or at a
  package it stands for. The part of #22714 that made a folder with no `Cargo.toml` `no-package` went too far and is
  withdrawn.

## What it costs

- **Runners.** In zone/runners' cargo-listed-root-only change, a folder with no `Cargo.toml` is listed through Cargo
  run from that folder instead of being refused.
- **cli.** Nothing: its `roots = ["crates"]` rows stand.
