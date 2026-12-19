# 0178: A Cargo root may hold packages

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Coord-runners' #13182 item 4 (harness-snapshot). It amends ADR 0151.

## What changed

- **Rule 11.7.**
  - A Cargo root may be the folder of one package, or a folder that holds packages its workspace lists, including a
    folder with only a workspace `Cargo.toml`. It stands for each package in it.
  - For Cargo, `no-package` means no package at the root or in a folder below it that its workspace lists.
  - A Swift root stays one package, and `no-package` for Swift is still no `Package.swift` at the root.

## Why

- **ADR 0151 overreached for Cargo.** It defined "no package" as no `Cargo.toml` at the root. But the code already
  expanded a Cargo root into the packages its workspace lists (`cjin-runner-cargo roots.rs`, `package_roots`),
  `init` writes such roots, and 9.17 says a root `init` accepts is one `prove` accepts. Read literally, 0151 would
  have made a working `jin.toml` a tool fault.
- **Why Swift differs.** 11.7 says outright that a Swift root is one package, and a nested `Package.swift` is a
  package only when `jin.toml` lists its folder. SwiftPM has no workspace that lists packages, so there is nothing
  to expand by.

## What it costs

None. The code already does it.
