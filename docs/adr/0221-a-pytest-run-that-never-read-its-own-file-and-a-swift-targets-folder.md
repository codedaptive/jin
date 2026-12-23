# 0221: a pytest run that never read its own file, and a Swift target's folder

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin. The pytest rule is the ruling of 2026-12-20 (#16577, with #16692 on the `ReadLost`
  root), built on the hotfix line (5befed16, be604518) but never written into the spec; Coord-runners asked again in
  #24356 and was answered in #24381. The Swift folder is #24382, on Coord-core's #24371.

## What changed

- **Rule 11.5, a new sub-bullet under "a program whose inputs nothing tells".** A pytest run whose traced root
  process recorded no read of the test's own file is inputs not known. It covers every file the repository tracks,
  with the declared `outside` files and the folder names, and the run is named once as a fault in the tracer. When
  the tracer already names that root `ReadLost`, that line is the one naming, and the result is still inputs not
  known. A root that recorded its own file's read and lost others keeps the reads that were seen. A root the tracer
  did not see (a protected program) is not this case.
- **Rule 7.5, a new paragraph.** Under SwiftPM, a test target's folder is the path SwiftPM reports for it
  (`swift package describe`), `Tests/<target>` only by default. Jin never takes a folder for a target by its name.
  A file folds to the target only when it lies under that folder.

## Why

- **The pytest rule closes a false green.** pytest reads the test file to run it, so a trace without that read has
  missed the run's reads, often all of them (the traced root was not the process that ran the test). Keeping only
  the reads that were seen would let a change to the real inputs leave the result standing. Inputs not known is the
  safe reading 11.5 already gives a program whose inputs nothing tells.
- **One cause is named once.** A `ReadLost` root and a missing own-file read are the same loss, so the more specific
  report names it.
- **SwiftPM decides a target's folder.** A manifest may set a target's `path`; a folder guessed from the name would
  fold the wrong files to the target, or none. Jin asks the tool, as it does for Cargo's workspace.

## What it costs

Runners carries the hotfix's `test_file_unread` check and its root-`ReadLost` guard into `cjin-runner-pytest`, with
their rows. Core's Swift fold takes each target's folder from the description SwiftPM gives.
