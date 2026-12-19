# 0182: A package whose reads are unknown stands for all its files

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Coord-runners' #13288 (Kong's finding on `cjin-runner-cargo` `outside_files.rs`,
  change f5cd54fc). It takes the runners' option (b), for a different reason, and applies it to `package_rows` too.

## What changed

- **Rule 4.13** gains a paragraph about a package a test is built from when Jin has no compiler trace and no
  dependency file for it. Every file under the package's folder stands in for what the compiler read, both in the
  repository and under a declared `outside` folder. Only three things are passed over: `target`, `.git`, and a package
  nested in its folder. `tests`, `benches` and `examples` are not passed over.

## Why

- **The question only arises when the reads are unknown.** The code uses this stand-in only when it has no record of
  what the compiler read for that package. In that case "unknown never counts as none" decides it: passing over a
  folder is a claim that the build did not read it, and Jin cannot make that claim.
- **The runners' reason is not the right one.** For a package that is a dependency, Cargo builds its library and its
  build script, never its tests, benches or examples. But a library can name a file in those folders as its path, or
  `include!` one, and a build script can read anything. That is enough to make the list unsafe.
- **What is passed over is never a build input.** `target` is build output (rule 11.8), and `.git` is git's own state.
  A nested package is a package of its own, covered when it is reached as a dependency.
- **One rule for both places.** `package_rows` (in the repository) carried the same list as `outside_files`. A rule
  that applied to one and not the other would make the same unknown count differently depending on where the package
  lives.

## What it costs

A change under a dependency's `tests`, `benches` or `examples` makes stale the results that stand on that package,
but only while Jin does not know its reads. The next build Jin sees narrows them again. The result is a rerun that
may not have been needed, never a missed change.
