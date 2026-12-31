# 0317: The gone-file look reads the listings that hold the folder

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-core (#41955, for core squash ykxqylsw). Bob may overturn it.

## What changed

- **Rule 11.6:** the look for gone files reads, of the listings kept for the root, each one whose folder holds the
  folder that could not be listed, or the file that could not be collected, from the root itself down to that folder.
  It names each test once however many of those listings list it.

## Why

ADR 0303 made a listing of part of a root that root's listing, answering only for the folder it listed, but did not
say which of a root's kept listings the gone-file look reads. Core built the walk from the root down to the failed
folder, the same listings that rule 11.6 says a failed listing answers for, read the other way. A listing of a part
beside the failed folder is not read, and a nested configured root's listings never are. The SPEC now says so.

## What it costs

Nothing: core built it so on squash ykxqylsw.
