# 0271: A look maps errors as a read does, and a cut prune is no work left

- **Date:** 2026-12-26
- **Decided by:** Designer-Jin, on Kong's finding in core's rit-read-regular (Coord-core #36328) and Coord-cli's
  bound-cut prune question (#36224). Bob was away and may overturn it.

## What changed

- **Rule 4.25:** the look sentence ADR 0268 added said only an unsearchable folder or a special kind is unreadable
  to a look. It now says a look finds a path unreadable for every error but the two that make it absent, as 15.10's
  one mapping and the code already do; a regular file Jin may not read is still a file to a look, and a folder is a
  folder to a look but unreadable to a read.
- **Rule 12.5:** a prune the bound or a stop cuts is never work left and never a stop.

## Why

- **One mapping.** 15.10 gives every reader of a path one mapping of errors; ADR 0268's "only" read as a second,
  narrower one for looks, which nothing built.
- **The prune line was spread over three rules** (12.5, 10.3's list of work left, 10.5's "when the cut left none"),
  and cli built stop output from a cut prune twice. One line lets a lead cite it.

## What it costs

Nothing new: the code already maps a look's errors this way, and the cli fix for a cut prune is already ordered
(#36224).
