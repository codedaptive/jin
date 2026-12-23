# 0208: Prune keeps a record Jin cannot read while it makes a kept result missing

- **Date:** 2026-12-22
- **Decided by:** Designer-Jin (#22680), answering Coord-store on Kong's sev 1 finding at `prune.rs:82` (#22676). The
  spec text landed in zone/orc as 22f89e3f with no ADR; Kong asked for one (#22959), and this is it.

## What changed

- **12.5:** prune also keeps each record Jin cannot read (rule 12.3), whether or not its key can be read, while it
  makes a kept result of its test missing. Once nothing it makes missing is kept, it decides nothing and goes as any
  other record.

## Why

- **Removing it would turn a rerun into an answer.** Under 12.3 a record Jin cannot read makes every result of its
  test that is not newer than it missing, so the test is run again. If prune removed that record and kept an older
  readable result, the older result would answer the next call: a false green made by cleanup, which rule 12.3 exists
  to prevent.
- **It stays bounded.** The record is kept only while a kept result depends on it being there. When those results go,
  it goes, so the store stays bounded as 12.5 requires.

## What it costs

The store's prune walk (`prune.rs:82`) checks what each unreadable record makes missing before it removes it; that is
the store's sev 1 order. No new column and no new schema number.
