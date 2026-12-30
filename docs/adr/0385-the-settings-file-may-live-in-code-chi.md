# 0385: The settings file may live at `.code-chi/jin.toml`

- **Date:** 2026-12-29
- **Decided by:** Bob through creator authorized Code Chi config adoption for 2.1 (#45777, via Director-Jin
  #45783). Designer-Jin settled the filename, the scope of the legacy file and the rules below. Applies to 2.1.x
  only. Bob may overturn it.

## What changed

- **Rule 2.8.** Jin's settings file is `.code-chi/jin.toml` or, from before 2.1, `jin.toml`, both at the repository's
  top folder. Where the SPEC says `jin.toml`, it means that file in either place.
  - **Only the top folder.** Jin reads only those two paths. A copy below the top or above it is an ordinary file of
    the repository. Jin never searches for one.
  - **Both present.** Both places holding a file is `bad-config`, naming both. Jin never picks one.
  - **Relative paths** stay relative to the top folder in either place.
  - **The settings digest** covers the settings, never the place, so moving the file leaves receipts answering.
  - **Reading changes nothing.** Reading never moves, copies, rewrites, reformats or creates the file. Moving it is
    the repository's own explicit step, such as `git mv`. Jin never overwrites a settings file.
  - **Defaults and checks stay Jin's own.** That covers this table, `bad-config` and `old-config`. Error lines name
    the file by its path.
  - **Only Jin's own file.** Jin reads no other file under `.code-chi/`. It never treats Cargo, third-party, team or
    other tools' files as its settings.
- **Rule 9.9.** `init` with no settings file creates `.code-chi/jin.toml`. With one present, it adds to it where it
  is.

## Why

Code Chi tools keep their settings under one folder at the repository's top, named by product. Jin's file joins
that folder without breaking any repository that has a `jin.toml`. Reading both places, with one file at a time,
keeps every existing repository working and gives a new one the new place.

These limits come from creator's brief: ccutillib's config-file pilot 27cd1a8a, explicit relocation only, no change on
read and no overwrite on conflict.
- **Refusing both files** makes a conflict loud instead of letting one file silently win.
- **Keeping paths relative to the top folder** means a moved file means exactly what it did.
- **Keeping the digest blind to the place** means the move costs no rerun.

Jin reads its settings with its own code. ccutillib may locate the file, but the defaults and validation stay in
cjin-config.

## What it costs

- One more path looked at on every call that reads settings.
- A repository holding both files stops with `bad-config` until it keeps one.
