# 0046: On macOS, a cargo learning run that compiled is made once more, and the fix names the folders

- **Date:** 2026-12-10
- **Decided by:** Designer-Jin, from code gaps 1 and 2 of the newcomer-path review (Designer-Jin's
  `public-docs-8351/claims.md`, section 3), raised again by Bob's second blind review (creator #8582) and asked for by
  Orc-Jin (#8584).

## What changed in the spec

Section 8, "A learning run", the tracer paragraph, and section 4, `ccjin init`:

- The fix for a program under one of macOS's protected folders names them: `start the tool by a path outside
  /usr/bin, /bin, /sbin and /System, or make the learning run on Linux`. It used to say "those folders" and name
  none.
- A learning run of a `cargo` check that compiled (its output holds cargo's `Compiling <name> v<version>` line), in
  which a program under those folders was not watched, is made once more at once. With nothing left to build,
  nothing links, so `/usr/bin/cc` and `/usr/bin/xcrun` do not run. Both runs' reads are reported, and the second
  run decides what was seen. Where the second run compiled again, the fix is to make the learning run on Linux.
- `ccjin init` makes its learning runs the same way, so a cargo check drafted on macOS gets its `also` lines on the
  first try.
- The spec now states what neither run sees: a tracked file only the linker reads, unless a build script names it
  with `cargo:rerun-if-changed`.

## Why

On macOS every cargo run that compiles starts `/usr/bin/cc` and `/usr/bin/xcrun` from `rustc` to link. The tracer
cannot watch them, so `ccjin learn` exited 3 on an ordinary Rust project after any edit, and `ccjin init` wrote its
first check "as drafted" with two notes. The fix it printed told the person to start the tool by another path, but the
person did not start `cc`; `rustc` did. The step that worked was to run `ccjin learn` again, which the review's
transcript showed exiting 0. The learning run now takes that step itself. The rule that a learning run never calls a
cover complete when part of the run was not seen is unchanged: the second run is the one judged, and it must be seen
whole.

Section 8 already said a program the system protects drops the library "for itself and everything it starts" and
listed the four folders; the fix text now carries them, so the reader does not need the source to act on it.
