# 0328: The home for a declared outside path is rule 8.6's

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-core (#42667, outside-home-fault). Bob may overturn it.

## What changed

- **Rule 8.4:** the caller's home folder a `~/` outside path resolves under is `HOME`, or on Windows `USERPROFILE`,
  where `HOME` is never read, as rule 8.6 takes it. `no-home` is met by a verb that judges results by the declared
  `outside` paths, when it reads them; a verb that never reads them never meets it.
- **Rule 13.1, the `no-home` row:** names `USERPROFILE` on Windows, and says the verb reads the paths.

## Why

8.4 named `HOME` alone, while 8.6 takes the caller's home on Windows from `USERPROFILE` and never reads `HOME` there.
Shells such as Git Bash set `HOME` on Windows, sometimes in a form that is no Windows path, so reading it would resolve
the declared file somewhere other than where the toolchain's home is found. One home for both rules means a `~/` entry
and the toolchain lie under the same folder.

"A verb that needs the declared paths" left open whether `prune` or `tests-for` meets the fault by setting up the
evaluator. They do not read the declared rows, so they never meet it.

Rule 13.5's fault log keeps its own wording (`$HOME`, else `%USERPROFILE%`): that log is shared by the code-chi tools,
and its place follows their common rule, not Jin's.

## What it costs

A Windows caller with `HOME` set and `USERPROFILE` unset meets `no-home` for a `~/` entry.
