# 0383: The listed-folder wording matches the equal-names rule

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering core's review notes on core 197be170 (#45654). It is a 2.0 doc fix: the
  SPEC now says what ADR 0382 built, and no code changes. Bob may overturn it.

## What changed

All three changes are to rule 12.2.

- **A name gone again or back again.** It is a change only with `watch = true`, where a report of it counts. By
  default only the look at the run's end judges a listed folder, so only names that differ at the end count. The
  old sentence said such a name was always a change, which no end look can see.
- **Names Jin cannot read or date.**
  - A listed folder whose names Jin cannot read at the end has changed.
  - One whose names give the digest holds even when Jin cannot date it or a folder under it, since its date is not
    asked.
  - One whose names differ is never explained when Jin cannot date it.

  The old sentence, "a folder Jin cannot read or date is never explained", conflicted with ADR 0382.
- **When the names differ.** The difference is explained only when the run made or removed a name there and the
  names as now listed, less those names, give the digest. A name the run removed is not put back. So when the run
  removes a name it listed, the folder has changed, and the look errs to a run not kept. ADR 0381's "start names
  less the run's own" could not be computed: the start names are the digest.

## Why

Core's review found that the three sentences no longer agreed with the equal-names rule, or with what core built
(cjin-evaluator names_changed.rs). Putting a removed name back would keep more runs, but it needs the order of the
run's events. That waits for 2.1, with the names carrier (next review 29697c19).

## What it costs

A run that removes a name it listed in that folder is not kept, and repeats.
