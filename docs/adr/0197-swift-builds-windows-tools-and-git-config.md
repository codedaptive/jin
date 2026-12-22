# 0197: Swift linked files and working builds, Windows tool variables, program lookup, git configuration

- **Date:** 2026-12-21
- **Decided by:** Designer-Jin, on Kong via runners (#17269), runners (#17362), Orc (#18828, #19635) and edges
  (#19439). Bob approved landing it on 2026-12-21 (creator #19893). For a Ting that is not found, Bob's J-NO-TING (b)
  applies.

## What changed

- **Rule 11.10, SwiftPM:**
  - What was built for a target includes its linked file. That file is kept only when its target and every target
    linked into it are kept.
  - A Swift run builds in `.git/ccjin/<run>` of its checkout, in `.build/ccjin-<run>` when git ignores that and it is
    no link, or else in the state folder, which the call says once.
  - That build lasts one run, and a folder left by a run that died is removed by the next call.
- **Rule 8.6, Windows:**
  - The home is `USERPROFILE`.
  - `SystemRoot`, `ProgramFiles`, `ProgramFiles(x86)` and `ProgramData` are kept with the caller's values.
  - The Windows names of the home are never kept.
- **Rule 8.6, finding a program:** Jin finds every program it starts, Ting included, as the caller's shell would: on
  `PATH` in order, with `PATHEXT` on Windows, and never in the current folder. A Ting that is not found is not
  installed.
- **Rule 11.8:**
  - git calls read the caller's configuration, including files chosen by `GIT_CONFIG_GLOBAL`, `GIT_CONFIG_SYSTEM` and
    `GIT_CONFIG_NOSYSTEM`.
  - Per-call overrides from a parent git are not read.

## Why

- **Copied executables.** SwiftPM judges by file times. A copied executable whose target or a dependency changed would
  look up to date, and a test that runs it would pass against another folder's code.
- **Windows linking.** A traced Cargo build on Windows linked with Git's coreutils `link`, not MSVC's, because the run
  kept only `PATH`. `windir` and `ComSpec` are not kept, since nothing has shown a need. Add one only when a run
  shows it.
- **Program lookup.** A `.cmd` shim ahead of a later `.exe`, a copy in the current folder only, and a path holding a
  space and `&` each found or missed a different Ting than the caller's shell would.
- **git configuration.** Dropping every `GIT_CONFIG*` variable changed what `ls-files -o --exclude-standard` and
  `status` answer for a caller whose excludes file is set through `GIT_CONFIG_GLOBAL`. ccvcslib, which this code
  replaced, kept those variables.

## What it costs

A Swift run no longer reuses its last working build, though it still starts from the cache. Windows rows are proven on
Windows (rule 18) and gate nothing else.
