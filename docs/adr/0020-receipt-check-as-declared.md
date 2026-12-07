# 0020: A receipt's `check` part holds the check as declared

- Date: 2026-12-07
- Decided by: Designer-Jin, on Coord-cli's question (#5747) from Kong's finding on wo-cli-89, while Bob is away.
  Coord-cli's pick taken.

## What changed in the spec
- **Section 7, the receipt's `check` part.** It held "the fields from the check file ... exactly what the hash
  counts". It now holds the check as declared, every field from the check file, `limit` and the other fields the hash
  leaves out included. The definition's hash beside it still counts only the fields section 8 names.

## Why
The row's own purpose is that "the run can be repeated from the receipt alone", and a repeat needs the fields the hash
leaves out: `limit`, `tools`, `results`, `broken_when`, `outside` and the rest. Every receipt `ccjin` has written
already carries them, so the code stays as built and no receipt reads differently. The other choice, dropping those
fields from the receipt, would change the receipt for no gain and make a receipt worse at the one job the row names.
What decides whether a receipt answers is unchanged: the hash, over the fields section 8 lists.
