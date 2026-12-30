# 0387: ccutillib reads the Code Chi place, init edits text, and `CJIN_CONFIG` stays

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering Orc (#45810, reading ccutillib 27cd1a8a from creator's copy, #45801).
  Applies to 2.1.x. Bob may overturn it.

## What changed

- **Rule 2.8, the Code Chi place.** Jin finds `.code-chi/jin.toml` and reads its bytes only through ccutillib's
  config-file interface. That interface names that one path and never searches.
  - A read error is never taken as absence.
  - The legacy `jin.toml` is read at its one path by Jin's own reader.
  - The both-places check and all validation stay Jin's.
  - Jin never writes through ccutillib.

  ADR 0386's text ("finds the file in the two places ... only through ccutillib") could not be built: the interface
  covers only the Code Chi path.
- **Rule 2.8, `CJIN_CONFIG`.** When set and not empty, it names the one settings file Jin reads, in place of both
  places, for tests and tools.
  - A relative value is taken from the folder the call runs in.
  - Paths in that file stay relative to the repository's top folder.
  - Reading never changes it.

  This is what the code does today, now written down.
- **Rule 9.9, how init writes.** `init` edits the file's text, keeping comments and formatting, at the path
  ccutillib names or at the legacy path. It never writes through ccutillib, whose write replaces a whole file. It
  creates a file only where none is, and never replaces one that appeared meanwhile.

## Why

- **The legacy path is not a Code Chi path.** Routing it through ccutillib would mean teaching that library one
  product's old name.
- **init writes one way.** Orc offered two options: write through ccutillib only to create a missing file, and keep
  Jin's text edit for an existing one; or ask creator for an edit that keeps formatting. I took a third. A single
  text-edit writer covers both creating and adding, keeps a user's comments, and can create the file only where none
  exists. Two writers would differ on exactly the case that matters, a file that appears between the check and the
  write.
- **`CJIN_CONFIG` stays,** in the code and about 30 test files. It is a deliberate override that a call sets
  explicitly, not a search, so it does not reopen "top only". Removing it would rewrite those tests for no change in
  what Jin does.

## What it costs

- **A second reader.** Jin keeps its own reader for the legacy path only.
- **A private pin.** ccutillib is pinned by git revision on a private repository, with `publish = false`. That is fine
  on develop-2.1.x, but it must be settled before any public release (next review).
