# 0151: A root with no package is `no-package`

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Orc-Jin's #12749 (runners #12734). It takes Orc's word and slower path, and adds
  two limits.

## What changed

- **Rule 11.7** gains a paragraph. A Cargo or Swift root with no `Cargo.toml` or `Package.swift` at it is the tool
  fault `no-package` for that root.
  - The fault names the root and the file it lacks.
  - The other roots go on, as with a build that passes its deadline.
  - A root that a sparse folder leaves out is not this case: it is left out (4.9).
- **13.1's reason table** gains `no-package`. Its slower path is the manifest added at the root, or the root taken
  out of the runner's `roots`.

## Why

- **Runners already exit 4 here with no reason word,** and 13.1 needs one for every tool fault. A missing manifest
  says nothing about the code; it is how `jin.toml` and the folder disagree, so exit 4 is right.
- **The word names the kind of fault, not a program.** The same word serves both runners.
- **Only that root stops.** The other roots' tests say true things about their code, and 10.13 already lets the other
  roots go on when one root's build passes its deadline. House rule 3 forbids stopping more than the fault touches.
- **A sparse request folder must not trip it.** A folder cut without a root's files lacks the manifest because the
  sparse checkout left it out. 4.9 already covers that case, so it is no fault.

## What it costs

None.
