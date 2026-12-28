# 0293: Listing stops rank by their moments

- **Date:** 2026-12-27
- **Decided by:** Designer-Jin, answering Orc-Jin for Coord-core and Kong (#40915, #40918). Bob was away and may overturn it.

## What changed

- **Rule 9.1** ranks listing stops by the moment each was met, never by the walk's order alone; two listings that
  ran at once rank by which ended first.

## Why

Rule 9.1 gave each stop its own moment, then said the listing stops therefore rank in walk order. That holds only
when listings run one after another. When they overlap, a later root's listing can fail first, and the two sentences
disagree. The moments are the rule; the walk's order was only what they gave in the simple case.

## What it costs

Core already ranks its listing stops by moment (Report.listing_stops). No other code waits on this text.
