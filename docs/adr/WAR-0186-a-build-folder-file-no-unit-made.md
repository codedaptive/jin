# WAR-0186: A build step that reads a build-folder file no unit made
- **Date:** 2026-12-19. **Was:** ADR 0186. **Decided by:** Designer-Jin, on Coord-runners' #13344 (92dcd58a, #13218).

## What it works around, and why
This WAR covers the first part of ADR 0186 (Q1): a build step that reads a build-folder file no unit made.
The second part (Q2) stays a decision: a test that reads such a file while it runs keeps its result, the file is named once, and the result takes the widest cover.
The case was Tao's `libserde_derive` library, a leftover in the build folder.
Rule 11.8 says that for a build step the read is no input. It is never named and never refused.
The build, the results and the listing are kept.

## What could go wrong while it stays in
The ADR's own cost: "Q1: nothing. Fewer listings are made afresh."
Kong's reading of rule 11.8: "A build step reading a leftover build-folder file has no input; a clean rebuild would differ."
The leftover can change or go, and the stored results still answer.
The user is told the tests are proven by a build that a clean checkout would not make the same way.

## The proper fix, and its owner
Jin's build folder is its own (ADR 0098).
So remove files no unit made before a build, or carry the leftover's hash as an input.
Pass over only the reads that rustc's crate search turned down.
Owner: runners.

## The files that implement it
Paths are at branch stack/cleanup. Q1 is confirmed by reading the code, with one difference from the ADR.
- `crates/cjin-runner-cargo/src/build_files.rs`: `generated_by` returns an error for a file with `Producer::Unknown` or no producer; in `classify` that read goes into `unknown` and is taken out of the inputs.
- `crates/cjin-runner-cargo/src/provenance.rs`: writes the note "{} reads target files Cargo did not attribute: {}" and keeps the build.

The difference: the ADR says the read is "never named". At stack/cleanup it is written as a note line.

Q2, the decision part, is in `crates/cjin-runner-cargo/src/artifacts.rs` ("{program} (inputs not known): results cover every tracked file for {ids}") and `crates/cjin-execution/src/widest_cover.rs`, called from `crates/cjin-execution/src/execute.rs`.
