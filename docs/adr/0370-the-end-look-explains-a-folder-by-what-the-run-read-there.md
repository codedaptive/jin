# 0370: The end look explains a folder by what the run read there

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering core (#44808, Kong's two readings on core d1cde15f). Bob may overturn it.

## What changed

- **Rule 12.2, the end look.** A moved folder is explained when two things hold. First, every name the trace shows
  added or removed there is the run's own or one the walk passes over. Second, what the run read there still holds.
  - **A folder the run listed:** its names at the end, less the run's own, are the names the run listed. This is
    unchanged.
  - **A folder the run did not list, but read an absent path in:** each such path is, at the end, absent or one the
    run made. Before this, the rule asked for a listing that such a folder never has, so its move could never be
    explained.
  - **A rename** counts as a removal where the name was and an addition where it went.
  - **A folder the run made** counts as a name it made, so it explains its parent's move whatever it holds.
  - **A folder Jin cannot read or date at the end** is never explained.
- **Rule 15.2:** a new bullet, the end look. The rows source takes the run's own evidence from the trace: names made,
  names removed, and renames as both names. An untraced run gives none, and then every moved folder has changed.

## Why

ADR 0369 dates the folder of each path a run read as absent. Read literally, its explanation needs the names the run
listed there, which a folder the run only probed never has. So any traced run that probes for a missing file and
writes anything beside it would never be kept, run after run. One example is a test that checks an optional config
is absent and then writes a log beside it. The move it makes is fully its own, so that cost buys nothing.

What the run read in such a folder is only that some paths were absent. Those reads still hold when each path is
still absent, or the run made it itself. A name another process added beside them changes nothing the run read. A
name another process added and then removed during the run is the same limit a listed folder has. The watch still
catches it where its report arrives, and ADR 0369 already accepts that.

A folder Jin cannot read or date at the end leaves no proof that anything holds, so it has changed. That was core's
pick, and it stands.

## What it costs

- One more look per path the run read as absent, at its end. That is in proportion to what the run read, which rule
  10.9 allows.
- An untraced run still cannot explain any move. That is unchanged from ADR 0369.
