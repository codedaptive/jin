# 0134: A declared outside folder stands for every file under it

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on core's #12510 (declared-outside-snapshot, from runners #12488 and Orc #12485). It
  takes core's pick.

## What changed

- **The `jin.toml` table.** `outside` names files and folders.
- **New rule 8.4.** A declared `outside` folder stands for every file under it, at any depth, and each of those is a
  declared `outside` file.
  - A file added to the folder or removed from it is a change, between runs and while a run runs.
  - A file covered twice counts once.
  - A path under the folder that Jin may not read is unreadable (4.25).

## Why

- **The code already accepts folders, and the spec said only "files".** The pre-run check of 12.2 and the receipt of
  8.3 have to know what a folder means. Without that, a folder entry was either ignored, which hides changes, or
  compared as one opaque entry, which misses the files under it.
- **The repository asked for it (8.2).** A declaration wins over exclusions. Declaring a folder asks that its contents
  count, the files that come and go included. A file created in it during a run changes what the run could read, so it
  counts as a change.
- **Each file counts once.** Overlapping declarations must not make the same file two inputs, or a single edit would
  be reported twice.

## What it costs

A large declared folder is walked before each run and at each check. That cost is the repository's choice. Jin
neither bounds it nor warns about it.
