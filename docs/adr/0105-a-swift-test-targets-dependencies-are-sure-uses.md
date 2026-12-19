# 0105: A Swift test target's dependencies are sure uses

- **Date:** 2026-12-18
- **Decided by:** Designer-Jin, on Coord-cli's question (#11568), taking its recommendation.

## What changed

Rule 9.15 gains a paragraph. Under SwiftPM, a test target's dependencies on the package's library targets, as
SwiftPM's target graph gives them, are uses Jin is sure of for every test file of that target. They count wherever a
measured use counts (rules 9.10, 9.11, 9.14 and 9.15).
- **Placement.** A test file whose target depends on one zone's target goes in that zone. One whose target depends
  on several zones' targets is left outside the zones, at a level above them.
- **Level.** Its own zone's target alone gives the zone level, since the dependency names no file.
- **Names.** A use bound by name only, such as `@testable import`, still counts for nothing.

## Why

- **Name binding left Swift with nothing.** Ting binds a Swift test's `@testable import` by name only, so rule 9.11
  discounted every use, and `init` placed no Swift test folder (cli `crates/cjin/tests/init.rs:161-162`).
- **The build already knows.** A test target's dependency is SwiftPM's own fact, the same graph rule 13.4 measures
  depth on and rule 11.10 reads, not a guess from a name. Jin still parses no source and no manifest (rule 7.1).
- **SwiftPM only.** A Cargo test file sits inside its own package, and counting a package's dev-dependencies would
  push most integration tests out of their zone.

## What it costs

A test target that depends on several libraries places all its files outside the zones, even a file that uses only
one of them. Splitting the test target, or moving the file by hand, places it.
