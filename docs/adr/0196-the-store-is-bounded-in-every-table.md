# 0196: The store is bounded in every table, and two calls never prune each other's work

- **Date:** 2026-12-21
- **Decided by:** Designer-Jin, on the store lane's questions (Coord-store #17291 to #19325, Orc #17294, #18225,
  #19254). Bob approved landing it on 2026-12-21 (creator #19893).

## What changed

- **Rule 12.5:**
  - Results, receipts and listings are kept on the 2 newest codes, down from 5.
  - Listings are bounded as results are.
  - A kept result keeps its output only when it is a failure, error or dispute, or the newest pass. A long output is
    kept as its first and last 32,768 characters.
  - The store keeps the 20 newest calls and their findings, and build records used in the last 7 days.
  - Learned programs with no registration left go.
  - An input group stays while anything still names it.
  - Receipt commit records go with their receipt.
  - Jin's own build is saved with each result. It is never an input.
  - **Live holds.** A writing call opens its record at its first write and holds what it saves or answers from. A
    `prove`'s close settles what its folder and commit need, ordered by start. A call that never closed lapses one
    hour after its last write.
- **Rule 12.6** follows: `init` and `forget` record too, the newest 20 are counted by start order, and holds are kept
  apart from the records.
- **Rule 12.3:**
  - Each unreadable record is named once per call.
  - An older store (schema 2 to 4) is read block by block and stops at the first gap. A record that cannot be decoded
    is deleted on rewrite, and the damaged-set repair runs once.
  - One schema number means one shape on every line of Jin. An unknown number gets nothing written.
- **Rule 4.23:**
  - An earlier Jin's skip-error is decided once, from the whole output, and kept as skipped.
  - An older store is settled once at its first open for writing. Until then it is not ready.
  - A skip replaces only the passes stored for the code it ran on.
- **Rule 10.11:** what the store keeps is cut only as 12.5 says.
- **Rule 9.28:** `show` prints an output as the store keeps it.
- **Rule 9.29:** `prune` removes nothing when git cannot name the live folders and branches.

## Why

- **The 10-16 GB stores came from what 12.5 did not bound.** Full outputs of every pass, every listing for every key
  (61% of Dan's 22.76 M input members), and five codes of full member lists per test were all kept.
- **Every removal is safe.** It only makes a result, receipt, listing or build record missing, and a missing one
  reruns or rebuilds. It never gives a stale answer.
- **Holds protect calls that run at the same time.** A call that worked and then could not save, because another call
  pruned what it rested on, is a damaged call. The product rule says two calls at once do not damage each other.
- **Schema numbers must not collide across lines.** The running line and develop each gained their own schema step.
  A number that means two shapes would let one binary misread the other's store.

## What it costs

A return to a code older than the 2 newest reruns its tests once. A pass's output older than the newest is gone,
though its verdict stays.
