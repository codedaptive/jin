# 0214: Cargo reports a root's workspace, and what follows from that

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin (#23418), on four points Kong raised in runners' builds-from-g4 review (Coord-runners
  #23408). It finishes what ADR 0211 began.

## What changed

- **The workspace bullet in section 10.** A root's workspace is the one Cargo reports for it: the `workspace_root` of
  `cargo metadata` run at the root. Jin never looks for it itself. Before this change the text said "the nearest
  folder above it whose `Cargo.toml` has a `[workspace]` table".
- **Rule 11.7, a member is a root.** The folder of one package is a root whether or not the package is a workspace
  member. A member is listed and built at its own manifest.
- **Rule 11.7, a package its workspace leaves out.** A listed package under a workspace that does not list it is a
  listing that fails. That counts as its build failing (rule 11.6): a stop, with what Cargo printed. It is neither
  `tool-failed` nor `left-out`.
- **Rule 11.7 and the `lock-stale` row, the lock.** A root's `Cargo.lock` is the one Cargo uses for it. For a member,
  that is the workspace's. The slower path commits that file.

## Why

- **One finder.** The old bullet described a walk up the folders. That is the walk my #22714 removed, and it can
  disagree with Cargo, for example about `package.workspace` or `exclude`. Cargo's own answer is the one every build
  uses.
- **A broken workspace is the repository's code.** A workspace that does not list a package it holds makes
  `cargo test` fail there too. So the failure says something about the code, and a tool fault would be the wrong
  class. `left-out` keeps its one meaning: what a sparse folder lacks (rule 4.9).
- **The lock path names the real file.** `<root>/Cargo.lock` does not exist for a member, so a slower path that named
  it would send the reader to a missing file.

## What it costs

- **Runners.** `home_of.rs:12` reports a package its workspace leaves out as a failed listing instead of
  `tool-failed`, and the lock it checks for `--locked` is the workspace's. Nothing else changes.
