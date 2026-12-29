# 0347: A save writes nothing over a damaged record of its own id

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-store (#43248, after #43239). Bob may overturn it.

## What changed

- **Rule 12.3:** where the record a save would write has the damaged record's own id, such as a receipt, which the
  store keeps one of per id, the save names the damaged record, writes nothing for that id, and what that record
  would have answered stays missing until the prune removes the damaged one and a later save writes it.

## Why

0341 says a damaged record is never overwritten and a save writes its own beside it. The store keys receipts and
their file states by id alone, so a new receipt cannot sit beside a damaged one of the same id, and the store was
repairing it in place. Overwriting breaks "a receipt is never changed" and 12.3's no silent repair. Keying receipts by
id and sequence would be a schema change and a migration for a rare case, and 0246 already invalidates rather than
converts. Writing nothing costs one call without that receipt: its node is not proven there, the tests' own results
are saved as usual, and the prune (0345) clears the damaged record so the next save writes normally.

## What it costs

A node whose receipt record is damaged goes one more call without a receipt.
