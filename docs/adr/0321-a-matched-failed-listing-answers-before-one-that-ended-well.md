# 0321: A matched failed listing answers before one that ended well

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-core (#42237). Bob may overturn it.

## What changed

- **Rule 11.6:** when a kept failed listing and a kept listing that ended well both answer for the same folder, the
  failure answers, whichever is newer.

## Why

Both listings answer only where every file they were seen to read is the same, so when both match, the same seen
files gave two outcomes. The listing depends on something Jin did not see, such as the environment, a flaky import or
a tool. So the listing that ended well does not show that the root lists whole. Rule 4.18 already settles the matching
case for tests: a stored failure for the same code answers before anything else. A listing follows the same rule. The
alternative, listing afresh, would make the outcome a coin toss on each call and hide the failure the user needs to
see.

## What it costs

A root whose collection fails only now and then keeps showing its failure until a file it read changes, as a flaky
test's failure does. Core's `matching_inventory` already behaves this way.
