# 0194: A declared outside path under the caller's home

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on creator's #13542 (aimodel #41174). No change to what Jin does; the spec now says
  what the code already does.

## What changed

- **Rule 8.4** gains a paragraph:
  - A declared `outside` path is relative to the repository's top folder, absolute, or starts `~/` for the caller's
    own home folder, never the test's scratch home. The code already reads it this way (cjin-evaluator
    `stored.rs` `resolve`).
  - A test does not see the caller's home folder. A test that needs a file there is told where by an absolute path or
    a variable named under `caller_env`, and the file is declared under `outside`.
  - Jin never gives a test the caller's home folder.

## Why

- **The question was whether a run keeps the real HOME, with traced reads under it counting as outside files.** No.
  Rule 8.1 (r10) says an undeclared file outside the repository never counts. A real home would hand every test the
  caller's dotfiles, caches and configuration, each an input nobody declared. Counting traced reads under it would
  overturn r10 and make results go stale on files that are not the test's business; not counting them would let a
  result hold while what the test read changed.
- **The repository already has both switches.** `caller_env` makes a variable's value key the receipt (8.6), and
  `outside` makes a file's bytes key it (8.2). A test that reads `~/devlop/ai-model-lab-runs` names the folder in a
  `caller_env` variable and declares it under `outside`; the receipt then holds exactly when both are the same.
  The teams' workaround is the rule.
- **Tools under the home folder are not inputs.** A virtual environment or toolchain the test finds through `PATH`
  or a toolchain variable locates a tool (8.1, 8.6 "Where the tools are"); its version, not its bytes, is recorded.
- **The `~/` spelling was in the code and not in the spec.** Writing it down lets a repository declare a path under
  each caller's own home without an absolute path that holds on one machine only.

## What it costs

A test that finds its data through `$HOME` or `Path.home()` fails under Jin until it is given the path by a variable
or an absolute path. That failure is honest: its answer depended on whose home it ran in.
