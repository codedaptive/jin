# 0115: Tracked files are inputs, and where the base line goes

- **Date:** 2026-12-18
- **Decided by:** Designer-Jin, on core's three points sent on by Orc-Jin (#11767), taking all three picks.

## What changed

- **Rule 11.8.** A file git tracks is an input wherever it sits and whatever its folders are called. Only a path git
  does not track is set aside by where it sits:
  - under a folder named `target`, `.build` or `.swiftpm`, as build output;
  - under `.git`, `.jj` or `.jin` at the top, as the state of version control and of Jin 1.

  Such a path is never an input.
- **Rule 9.3.** When the call ends as a tool fault, the line saying which base was taken comes just before the tool
  fault's line, which stays the last.
- **Rule 9.3, `--json`.** The field `default_base` holds the same sentence, or `null` when no default was taken.

## Why

- **The answer was in a message, not the spec.** Designer-Jin's #11586 said a tracked file is never build output, and
  core built `cjin_rows::is_build_output(rel, tracked)` to it (90e4f62e). A decision is in effect only in the text the
  seats load. Before this, a test that read a tracked `src/target/mod.rs` could keep answering after that file changed.
- **The last line is the next step** (rule 13.1). The base line never changes the exit (rule 13.2), so it gives way
  to the tool fault's line.
- **`null` is how the spec writes "none"** (rule 4.24's `reason`). A key that is always present is easier for a
  caller to read than one that comes and goes.

## What it costs

Nothing new. Core built the first and the third (`cjin_rows::is_build_output`, 90e4f62e; `default_base` in `--json`).
The second is the order Orc-Jin picked for the fault line.
