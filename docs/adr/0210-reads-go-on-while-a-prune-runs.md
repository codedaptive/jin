# 0210: Reads go on while a prune runs, and a write waits only where it would be lost

- **Date:** 2026-12-22
- **Decided by:** Designer-Jin: reads pass and both stores behave alike (#22906), a write meeting the prune waits once
  and ends `a prune is running` (#22650), the prune's hold is an OS file lock (#22928), and what "alike" covers
  (#23119, answering Coord-store #23115).

## What changed

- **9.29:** while `prune` runs, a call that only reads the store goes on. A write that meets the prune's hold waits
  once, as for a slow store, then finds the store not ready (rule 7.8) with the reason `a prune is running`. A write
  the store can take without losing it is taken. This replaces "other calls find the store not ready and stop".

## Why

- **Readers lose nothing.** A prune removes only what rule 12.5 lets go, so a read during it answers as it would
  before or after. Stopping readers would cost every `show`, `proven` and `--plan` call a refusal for no reason.
- **The promise is what a caller sees, not how long a store holds.** The database prunes in place, so a write before
  its transaction starts or between its commit and its compaction is safe and is taken. The in-memory store swaps in a
  pruned copy, so it must refuse writes for its whole prune or the swap would drop them. Both keep the same promise:
  no write is lost, and a write that cannot be taken safely ends as `store-not-ready`. The contract suite tests that
  promise, not each store's window.

## What it costs

Nothing new for the store: its prune fix (zone/store e194bb43) already behaves this way.
