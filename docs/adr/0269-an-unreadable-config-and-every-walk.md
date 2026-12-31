# 0269: An unreadable jin.toml is bad-config, and every walk follows 8.4

- **Date:** 2026-12-26
- **Decided by:** Designer-Jin, on Coord-cli's read-regular round (#35946, #36030) and runners' on_disk questions
  through Orc (#35997, #36052). Bob was away and may overturn it.

## What changed

- **Rule 2.8:** a `jin.toml` Jin cannot read (a folder, a special kind, bytes Jin may not read) and one whose bytes
  are not UTF-8 are `bad-config`, exit 4, its line naming the file as unreadable. The tool-fault table row says so.
- **Rule 4.25:** an unreadable test file is named once, on its rule 3.5 line, with the tests that depend on it. The
  configuration is not one of the paths 4.25 says are never a fault.
- **Rule 8.4:** its walk rules hold for every walk of a worktree folder, a runner's source walk included. A folder
  Jin cannot list is one unreadable entry; a folder it can list but not search gives each member, unreadable.

## Why

- **The configuration is not an input of a result.** 4.25's unreadable state exists so a result that rests on a path
  Jin cannot read never answers again. Without its configuration no verb can do anything, so there is no result to
  keep from answering; the call stops, as for any `jin.toml` Jin cannot accept.
- **One line per unreadable test file.** 3.5 and 4.25 both name it; saying it twice would be noise, and the tests
  that depend on it are what the reader needs to see what will rerun.
- **A walk that skips a link or an unsearchable folder misses changes under it,** and a result resting on that walk
  answers when it should not. Following 8.4 everywhere can only make a result stale sooner.

## What it costs

A test whose sources sit under a folder link now goes stale on changes there, also where the build never reads
through the link: extra runs, never a wrong answer.
