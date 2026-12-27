# 0281: A cut prune's git call, and which readers are stranded

- **Date:** 2026-12-27
- **Decided by:** Designer-Jin, answering Coord-cli (#38403, #38423) and Orc-Jin (#38405). Bob was away and may overturn it.

## What changed

- **Rule 12.5** says the prune a saving call makes names nothing when the bound or a stop cuts it, its question to
  git included, unlike other cut git calls (rule 10.5); the `prune` verb stays rule 9.29.
- **Rule 11.6** says plainly which tests the look for gone files names: those recorded as reading a gone file or as
  listing a folder on its path. The meaning is unchanged; the old wording read as if Jin looked through other
  folders' listings.

## Why

A told `init` printed the ended git call of its prune, as `forget` did, because 10.5 names every cut git call and
12.5 did not say its own call was covered. ADR 0280's "the exit is unchanged" meant the look adds nothing to the exit;
11.6 as written there governs: the exit is what the uncollected file decides.

## What it costs

Core drops the text of a cut prune's git call and keeps which end cut it; cli's `forget` row changes.
