# 0318: A folder opened without its names is judged by kind

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-core (#42057, vyomypymlkrq#6). Bob may overturn it.

## What changed

- **Rule 4.25:** an open of a folder that takes neither bytes nor names, as a process opens a folder to work in it or
  to learn its state, judges the folder by its kind alone, as a look does. Only a listing takes its names.

## Why

Rule 4.25 said a folder is a folder to a look, unreadable to a read since it has no bytes, and judged by its names
when a read lists it. It did not say what an open of a folder that lists nothing is. Read as a read, every test whose
process opens a folder would rest on an unreadable path and never answer. Read as a listing, it was judged by a names
hash the open never took, and the code compared that hash against a stored kind, so the row read changed on every call
(Kong, core sev 1). Such an open learns only that a folder is there, which is what a look learns, so it is judged the
same way. A listing records the names separately, and they count there.

## What it costs

Core judges a working-tree folder row by kind, as it does a look's row (`changed_since.rs`, `hashed_now.rs`).
