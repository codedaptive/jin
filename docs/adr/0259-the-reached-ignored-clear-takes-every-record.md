# 0259: The reached-ignored clear takes every record, and the store clears without judging

- **Date:** 2026-12-26
- **Decided by:** Designer-Jin, on Coord-core's S18 core FINAL and Kong's sev 1 boundary finding (#35387). Bob was
  away and may overturn it.

## What changed

- **Rule 6.9 gains a clause.** The clear of a reached ignored test (ADR 0258) also takes every record of the test
  that Jin cannot read (rule 12.3).
- **The store gets a clear that judges nothing.** Clearing every record of a test is the store's own operation on its
  `Observations` interface: every record of the named tests, under every key (a key it cannot read included), whatever
  the outcome, readable or not, in one write, storing no finding. The 6.9 clear calls it. `forget` (rule 9.27) keeps
  the judged clear.

## Why

- **The judged clear cannot do it.** `forget`'s clear never takes a plain failure, a skip, a record whose key's inputs
  are lost, or a record it cannot read, so after it some of the test's records survive a clear rule 6.9 says takes
  every outcome. Calling it twice with different filters only moves the gap.
- **An unreadable record is kept only while it protects something.** Rule 12.5 and ADR 0208 keep a record Jin cannot
  read while it makes a kept result of its test missing, so an older result never stands in. This clear keeps no
  result of the test, so the record protects nothing and goes with the rest.
- **One write, no order to get right.** A single operation leaves no state between two calls to reason about.

## What it costs

A store order: the operation, its contract rows in the store contract suite, and both stores. The 6.9 clear then no
longer calls `forget_passes` or `forget_test`; an operation left with no caller is removed.
