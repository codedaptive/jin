# 0389: A Code Chi path under a file is absent

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering Coord-core (#45834, ccutillib 27cd1a8a local_filesystem.rs). Applies to
  2.1.x. Bob may overturn it.

## What changed

- **Rule 2.8.** `.code-chi/jin.toml` is absent only where rule 4.25 calls a path absent: not found, or under a path
  that is not a folder. That holds whether ccutillib reports a missing file or the error for it, such as
  `NotADirectory` when `.code-chi` is a regular file. Every other error the interface gives stays `bad-config`.

## Why

Two sentences in 2.8 disagreed:
- the bullet on defaults and checks said a `.code-chi` that is not a folder leaves the file absent;
- the ccutillib bullet said no error the interface gives is ever absence.

ccutillib reports that case as `Io(NotADirectory)`. Rule 4.25 already gives the one meaning of absent, which
includes a path under something that is not a folder. So the more specific sentence was right, and the general one
now defers to rule 4.25.

## What it costs

Nothing. A repository with a file named `.code-chi` reads its legacy `jin.toml`, or has no settings file, as it did
before 2.1.
