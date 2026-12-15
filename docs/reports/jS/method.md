# jS verification method

The source edits stay in the jS worktree. This directory contains proposed spec text and local evidence. The creator's draft is untouched.

## Recordings

The baseline executable was built from `ba0aa921` before the edits. Both variants run `prove --record` until the first exit other than 5, then `prove`. Measurement uses separate state directories and the same 12-worker request. The input projects are disposable local checkouts. The sample definitions are in `dan.toml` and `ting.toml`. Each Dan root is a file, so each fresh inventory requires 83 sequential pytest collections even when cases run together. No source in either original project is modified.

Wall seconds include discovery, runner setup, recording and publication. The database size is the SQLite file and any WAL bytes after closing, excluding shared memory, cached bytecode, tool copies and build outputs. The saved inputs are shared sets. Occurrence counts expand the startup and compilation groups, so a row used by several tests can count several times.

The host was under substantial concurrent load. The observed times describe those runs only. The initial Dan grouped discovery used an intermediate fingerprint and ran zero tests. The final binary had to discover every file again. The first Ting attempt exhausted its Cargo build deadline. The two projects and the Jin suite share one Cargo target, so target lock waits and cold native builds can dominate the recording time.

## Historical selection

For each project, `replay.py` compares the actual test IDs, verdicts and registered inputs from the two stores. It checks database integrity, verifies that every discovered ID has an observation, and expands group references. It reads the 200 latest commits with `git log -200 --name-status --no-renames`. A rename therefore contributes both paths. Content changes select readers, including known symlink aliases. Additions, removals and type changes also select existence probes and listeners on the parent directory. IDs count once per commit.

The TSVs give counts for both strategies, omissions and extra selections per commit. The replay requires an empty per-case minus per-file set on every commit and equal verdicts. This follows the guarded replay in the jQ report. It applies today's input sets to historical path changes. It does not rebuild past inventories or assume a missed selection represents an actual test failure.
