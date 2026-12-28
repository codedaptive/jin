# 0316: A list and count that disagree is listing-incomplete

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Orc-Jin (#41872, listing-more-than-counted; runners and Kong disagreed).
  Bob may overturn it.

## What changed

- **Rules 11.6 and 13.1:** a listing that ended well is `listing-incomplete` when its list and count disagree either
  way, more tests listed than counted as well as fewer.

## Why

ADR 0312 named the case in front of it, fewer tests than counted, and ADR 0314 gave the reason under it: Jin cannot
show the list is the tool's whole and only answer. A list longer than its count fails that the same way: one of the
two is wrong, and Jin cannot tell which, so it cannot tell which tests the root holds. Running the extra tests on a
guess would prove tests the tool may not have meant, and dropping them would hide tests it did. Kong read "fewer" as
written; the wording was too narrow for its own reason.

## What it costs

Nothing: runners already treats any mismatch so. The row runners adds pins the longer list.
