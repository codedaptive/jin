# 0009: A learning run finds what a cover leaves out

- Date: 2026-12-02
- Decided by: Bob (creator #4129: "Add a learning run that records the files a check actually read and reports any
  outside its declaration, and have ccjin init use it"). The tracer, the scope of the report, the exit codes and init's
  `--no-learn` are Designer-Jin's.

## What changed in the spec
- **Section 8.** New paragraphs, "A learning run".
  - `ccjin learn` runs each selected check once, whole, with Jin's own tracer watching every process.
  - It reports each tracked path the run read that the cover leaves out, as a check-file problem with its `also` fix.
  - Not reported: untracked paths, paths outside the repository, and the files a runner names as its tool finding its
    way.
  - It writes no receipt.
  - The tracer:

    | Platform | How the tracer watches |
    |---|---|
    | Linux | `ptrace` |
    | macOS | a library of Jin's loaded through `DYLD_INSERT_LIBRARIES` |
    | Windows | a library of Jin's loaded into each process |

    Where part of a run can't be watched, the report names the program and the fix. On macOS this happens for
    programs the system protects; on Linux, where `ptrace` is forbidden.
  - Exit codes, first that applies: 2 when a read is outside the cover, 5 when the run hung or broke, 3 when part of
    the run wasn't seen, otherwise 0.
- **Section 4.** `ccjin init` makes a learning run of each check it proposes and puts what it finds into `also`.
  `--no-learn` skips this. Learning changes none of init's exit codes.
- **Section 6.** The `learn` row is added and the `init` row amended.
- **Section 20.** Acceptance item 34 is added.

## Why
A receipt stands while its cover is unchanged, so a file the run reads outside the cover can change and leave a wrong
receipt standing. Only a record of what the run actually read can find those files.

The tracer is Jin's own because Jin must be useful alone, with nothing installed and no administrator. Without root,
no tracer sees every program on every platform, so the run names what it couldn't see and never calls a cover
complete.

A learning run writes no receipt. The tracer slows the run, which would distort the receipt's times, and what the
report finds may change the cover the receipt would be keyed on.
