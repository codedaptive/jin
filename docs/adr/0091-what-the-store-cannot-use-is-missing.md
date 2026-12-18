# 0091: What the store cannot use is missing

- **Date:** 2026-12-18
- **Decided by:** Bob, as house rule 3 (Jin's creator, #11184; `~/dev_docs/code-chi.ai/work/METHOD-no-false-stops-2026-12-18.md`):
  "Unusable receipts: run fresh." Orc-Jin confirmed the reading (#11201). Designer-Jin wrote the rule.

## What changed

Rule 12.3 gains a paragraph, and the feedback table a row. What Jin cannot read or use in its store is missing (rule
4.20), and the slower path is to run fresh, never exit 4. That covers a record it cannot read, a database it cannot
open, and a database a newer Jin wrote.

- The tests it would have answered for run fresh where they are picked.
- An unreadable record is passed over, and what the run saves replaces it.
- A database Jin cannot open, or one a newer Jin wrote, is left as it is. Jin saves nothing to it and keeps the run's
  results for that run only.
- Each call says once what it could not use and why. It is never exit 4.
- Reading the store has a deadline: a call's store reads take at most 60 seconds altogether, and past that the store
  is unusable for the rest of the call. Added the same day: a prove spent 46 minutes in store reads (creator #11336,
  Bob 14:5x), and house rule 3 gives every wait a deadline. The deadline is on the reads together, because a slow
  store can stall a call through many reads that each stay under any per-read limit.

## Why

- **Only a failing test or build stops work (house rule 3).** A store Jin cannot read says nothing about the code, so
  it must not stop a proof. Before, it gave exit 4, "could not read what it needs".
- **Missing is already safe.** A missing receipt is a stale one (rule 4.20), and a test with no result never holds.
  Treating the unusable as missing can only make Jin run more, never let a pass answer that was not proven.
- **A newer Jin's database is left alone.** House rule 3 installs a tool beside the old one and goes back on a failed
  smoke check, so an older Jin can meet a database a newer one has already moved on. Writing into it, or replacing
  it, would lose the newer Jin's results once it is back. Running fresh costs only time.

## What it costs

- While the database cannot be used, every picked test runs, and nothing this run learns is kept for the next.
- A database that cannot be opened stays on disk until someone removes it. Jin says so on every call.
