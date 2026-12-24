# 0238: the files a build writes come from its last traced build

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin, answering Coord-runners #25644 (#25647) for Orc #25639, where the spec was silent.

## What changed

- **Rule 12.2 says which build outputs the before-run record holds.** It holds the files the last traced build of
  the same unit wrote.
- **The list is kept whether or not that build's run was kept.**
- **The bytes and mode come from disk.** Jin reads each listed file before the run starts. It never takes them from
  the stored build.
- **A file no earlier build wrote has no record.** It counts as changed.

## Why

- **Only the build knows what it writes.** Cargo's dep-info leaves out `target/`, so no other source names those
  files.
- **The record must show the file as it is now.** The disk before the start is that. A stored build shows an older
  state.
- **Keeping the list only for kept runs would loop.** A unit's first build has no record, so its rewrites count as
  changed and the run is not kept. With the list kept anyway, the next call clears them. The cost is one more call,
  never a loop.

## What it costs

- **One more call after each unit's first build.**
- **Reading each listed file before the run.** This is the same before-run reading 12.2 already asks for, now over the
  build's own outputs as well.
