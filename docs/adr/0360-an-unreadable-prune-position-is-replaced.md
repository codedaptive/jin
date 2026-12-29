# 0360: An unreadable prune position is replaced

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering Coord-store (#43860, store prune part B). Bob may overturn it.

## What changed

- **Rule 12.3:** the place the prune's walk reached, which the next prune starts from, is a record the store keeps
  for itself that every prune makes again. When a prune cannot read it, the prune names it once, walks from the
  beginning, and the place it saves replaces it. It is the one such record that is not left as it is.

## Why

Rule 12.3 leaves a damaged record the store keeps for itself as it is. For the prune's position, that leads to
starvation: every later prune would find it unreadable and start from the beginning, and would never be able to
save a new place. A prune bounded by its time would then never reach the far end of the store, which the bounds of
rule 12.5 depend on. The position carries no fact about any test or run, and the prune remakes it on every call, so
replacing it loses nothing. Restarting silently (`prune_walk.rs:30`, `unwrap_or_default`) read the damage as "no
position", which 12.3 forbids, and named nothing.

## What it costs

A prune that meets it repeats work an earlier prune already did, once.
