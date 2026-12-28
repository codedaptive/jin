# 0314: A listing Jin cannot read whole is listing-incomplete

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Orc-Jin (#41709, listing-count-unreadable, from runners #41706). Bob may
  overturn it.

## What changed

- **Rules 11.6 and 13.1:** the `listing-incomplete` item of ADR 0312 also covers a listing that ended well but that Jin
  cannot read whole: the count is missing or is no number, or a line Jin's own listing writes cannot be read, such as
  the report of a file the tool could not collect.

## Why

ADR 0312 named the short count. Runners asked about its neighbours, which the code already sorts as the same case
(`collection.rs`, `Failed::Incomplete`). They are the same case: in each, the tool says it ended well and Jin cannot
show it has every test. The count is how Jin knows the list is whole, and a file the tool could not collect must be
named with its own line (rule 11.6), so losing either leaves the root's tests not known. No test or build failed, so
it is no stop (rule 13.1), and the same command would read the same way, so it is not exit 5. It has a fault of its
own name, so it is not `internal`, which rule 13.1 keeps for anything else.

## What it costs

Runners gives these the tool fault `listing-incomplete` in the short-count fix-forward, as it does the short count.
