# 0009: A learning run finds what a cover leaves out

- Date: 2026-12-02
- Decided by: the owner (through creator: "Add a learning run that records the files a check actually read and reports any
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
- **Sections 4 and 8, the same day** (asked by checks; decided by Designer-Jin).
  - Section 4 now says what the checks reader has refused since the covers globs were built: an `also` item holding
    `*` or `?` is refused.
  - A learned path whose name holds either character can't be written in `also`. `ccjin learn` names the nearest
    folder above it whose path holds neither, as the one to add. `ccjin init` doesn't write such a path; its note for
    the check names the path and that folder.
  - Jin's own paths were already left out of the report, so init never writes them either.
- **Section 8, 2026-12-03** (asked by checks; decided by Designer-Jin). Exit 5 also covers a runner that cannot work
  out which packages the run builds: a command cargo refuses, or a package name in no folder or in two. Jin gives no
  list it could not work out. A `--manifest-path` naming a virtual workspace's manifest builds every member, as at
  that workspace's top, so its list is empty.
- **Section 8, 2026-12-03** (asked by Coord-cli; decided by Designer-Jin). A script whose interpreter the system
  protects, such as a wrapper run by `/bin/sh`, is named with the programs elsewhere that drop the library. Its fix is
  to make the learning run on Linux, as the code already said.
- **Section 8, later on 2026-12-03** (asked by checks; decided by Designer-Jin). A `-p` name that cargo cannot
  select is a command cargo refuses, so `ccjin learn` exits 5, even when exactly one folder holds that package. cargo
  can select the package of the manifest it loads, a member of that manifest's workspace, or a package one of those
  depends on by path, directly or through another. Why: with no workspace, `-p` naming a package elsewhere in the
  repository that the nearest package does not depend on gave an empty list, though cargo refuses that run. The
  section already named a command cargo refuses; this says which `-p` names that covers.

## Why
A receipt stands while its cover is unchanged, so a file the run reads outside the cover can change and leave a wrong
receipt standing. Only a record of what the run actually read can find those files.

The tracer is Jin's own because Jin must be useful alone, with nothing installed and no administrator. Without root,
no tracer sees every program on every platform, so the run names what it couldn't see and never calls a cover
complete.

A learning run writes no receipt. The tracer slows the run, which would distort the receipt's times, and what the
report finds may change the cover the receipt would be keyed on.

A file name may legally hold `*` or `?`, but `also` refuses both. If init wrote such a path into `also`, its own
proposal would fail to read back, and init would refuse to write it. Naming the nearest folder keeps the fix
something the reader accepts. The folder covers more than was read, which can cost a run but never gives a wrong
answer.
