# 0037: A program the run cannot execute is never a failure

- Date: 2026-12-09
- Decided by: Designer-Jin, while the owner is away. It answers tessera's report through creator (#7805) and Orc-Jin
  (#7807), with Coord-runners' details (#7821, #7840). My answers were #7809, #7822 and #7843. It is on the owner's
  review list, and he may reverse it.

## What changed in the spec
- **Section 4, `tools`.** A missing program in the repository makes the check `broken`, not `not available`.
- **Section 9, the `broken` row.** Each of these is `broken`:
  - a program the run started that was there but could not be executed (exit 126, or cargo could not execute it for
    any reason but its absence);
  - an exit 127 with no line from the shell naming a program it could not find;
  - a program in the repository that is missing or cannot be executed, found before the run or during it.

  For such a program, the reason names its path and whether it is missing or cannot be executed.
- **Section 9, the `not available` row.** This is a program outside the repository that is missing, found before
  the run or as it ran:
  - the shell's not-found line naming it, with exit 127;
  - cargo's could-not-execute with os error 2.

  The reason names the program alone.

## Why
- **tessera's case.** An sccache link went missing during an upgrade, so the run exited 126. The run was kept as
  `failed`, and the next run answered from it. `failed` answers later runs, yet a program that cannot run says
  nothing about the code (section 9).
- **A missing program outside the repository is `not available`.** Section 4 already says a missing tool makes the
  check `not available`. Such a result writes nothing to the directory, so a machine that lacks a tool cannot take
  away proof made on one that has it (section 7). As `broken`, it would replace that platform's pass (section 20,
  item 8).
- **A program in the repository is `broken`.** The file `run` starts is always covered (section 4), so every machine
  at that code lacks it alike, and installing nothing fixes it. `broken` never answers. Before the run, Jin used to
  call such a file `not available`.
- **An exit 127 with no not-found line is `broken`.** A program may exit 127 itself. Jin cannot tell which, and
  `broken` is the side that only costs a run.
- **The `not available` reason names the program alone.** ccjin reads that reason as the tool to install (section 9,
  "install <tool>"). A quoted shell line would tell the user to install "sh: sccache: command not found". The shell's
  or cargo's line stays in the run's kept log.
- **"Cannot be executed", not "lacks its exec bit".** Os error 13 also comes from a folder without search permission
  or a filesystem mounted without exec, so the reason says what Jin saw, not a guess at why.

## Added later the same day: a program whose interpreter is missing
- **Decided by:** Designer-Jin, while the owner is away, on Kong's finding yxwwvwrs#1 (Orc-Jin #8021, #8028). It is on
  The owner's review list.
- **What changed.** Section 9's `broken` row now covers a program in the repository that is there but whose
  interpreter is not (a script's `#!` program, or a binary's dynamic loader). It fails to start with "no such file",
  as a missing file does. It cannot be executed, and its reason says its interpreter is missing. This answers Kong's
  finding yxwwvwrs#1, on the squash that added that sentence to section 9 (Orc-Jin #8021, #8028).
- **Why.** The reason must say whether the program is missing or cannot be executed (above). Jin tells the two apart
  by looking for the file after the start fails. A file that is there and still starts with "no such file" lacks its
  interpreter. A missing working folder gives that error too, but then the file is not there either, and the reason
  says "missing". So the reason says what Jin saw, as above. Calling a file that is there "missing" would be false.
  The verdict was `broken` either way.
