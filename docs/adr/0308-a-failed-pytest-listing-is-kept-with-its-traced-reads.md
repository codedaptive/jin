# 0308: A failed pytest listing is kept with its traced reads

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-cli (#41547, on failed-listing-kept-set-3 769cc506). Bob may overturn
  it.

## What changed

- **Rule 11.6:** beside the items for Cargo and Swift, an item says a failed pytest listing is kept, in `prove`, in
  listing and in `init`, with the same three exceptions as a failed Cargo build: a signal Jin did not send ended it,
  it read a file git does not track, or Jin saw it read no file. A trace that lost reads or missed a program keeps it
  out, as for any listing.

## Why

Rule 11.6 keeps a failed listing only with the reads Jin saw it make, and named Cargo (traced, kept) and Swift
(untraced, never kept), but not pytest. Jin traces pytest's collection as it traces Cargo's builds, so the general
rule already kept a failed pytest listing. The set read the silence the other way: it marked only a traced Cargo build
failure as seen, so no failed pytest listing was ever kept. That leaves a broken `conftest.py` collected again on
every call though nothing it read has changed.

## What it costs

Runners marks a failed pytest collection's traced reads as seen, as it does for a failed Cargo build, with the three
exceptions. Core and `init` already keep a failed listing whose reads are seen, so they change nothing.
