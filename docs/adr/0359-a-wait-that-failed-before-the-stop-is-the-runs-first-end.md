# 0359: A wait that failed before the stop is the run's first end

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering core (#43845, Kong sev 1 on prebuild-met-order-set 3773d2be). Bob may
  overturn it.

## What changed

- **Rule 15.3:** "When Jin stopped it" now says "before any wait on it failed". A wait that failed strictly before
  Jin stopped the run is the run's first end, so Jin did not stop it, whatever Jin did after. It is the tool fault
  `internal`, met at that moment and ranked by rule 9.1, so before the bound or the signal it outranks exit 5.

## Why

Rule 10.10 already says the first end reached decides how a run ended, and 15.3 already gives a failed wait seen at or
after the bound or the stop to that end. But "When Jin stopped it" named no order, so it could be read to swallow a
wait that had failed earlier, as soon as Jin later stopped or cleaned up the run. Kong rated that a severity-1
finding, and the row `listing_pending_before_bound` keeps the fault. The text now states the order that 10.10 and
9.1 already gave.

## What it costs

Nothing new to build. Core ranks such a fault by its moment, after the walk.
