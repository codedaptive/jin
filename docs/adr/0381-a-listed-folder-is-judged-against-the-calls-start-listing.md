# 0381: A listed folder is judged against the call's start listing

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering core (#45600). It applies in 2.0 and replaces ADR 0380's rebuild there.
  Bob may overturn it.

## What changed

- **Rule 12.2, a folder the run listed.** The SPEC now says what core built on watch-switch-set 34f60b1f. Jin
  keeps a listing as the digest of the names git shows in that folder at the start of the call, less the names
  the walk passes over. A moved listed folder is explained only when both hold:
  - the run made or removed a name in that folder;
  - one of two digests matches. Either the folder's names as listed now give the listing's digest, or the start
    names do once the run's own names are left out.

  Otherwise the folder has changed. A name another process adds that git would show is not among the start names.
  The next call lists the folder afresh, so the name is a change between runs there.
- **ADR 0380's rebuild** waits for 2.1. It rebuilt the listed set from the end names, the run's made names and its
  removed names.

## Why

Core found that ADR 0380 cannot be built in core alone. The listing digest comes from cli's snapshot of what git
shows, taken once when the call starts (cjin context/mod.rs). At the run's end, core has only the disk:
- the disk holds git-ignored entries such as `target/` that the digest never had;
- the start snapshot cannot see a visible name added during the run.

Rebuilding the end side correctly needs cli to give a live view of what git shows. That is a new interface between
lanes, and the freeze leaves it for 2.1.

The as-built compare never serves a wrong answer. The stored digest is the start listing, and each call takes a
fresh snapshot. So a name another process leaves in the folder makes the stored result fail to match at the next
call, which runs it again. What it misses is a name added and removed again between calls, the same blind spot
ADR 0369 accepts.

## What it costs

- A run is kept when another process left a visible name in a folder the run listed and wrote in. The next call then
  repeats it, a call later than it would with a live view.
- A run that changes a listed folder's names in ways the start names cannot show is not kept, and repeats.
