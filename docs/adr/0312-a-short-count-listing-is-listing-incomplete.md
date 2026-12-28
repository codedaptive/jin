# 0312: A short-count listing is listing-incomplete

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Orc-Jin (#41695, short-count-listing). It corrects Designer-Jin's own
  #41644 (b). Bob may overturn it.

## What changed

- **Rule 11.6:** a new item. A listing the tool says ended well, yet that lists fewer tests than the tool counted, is
  the tool fault `listing-incomplete` in every verb. It is never a stop, never kept and never exit 5.
- **Rule 13.1:** the `listing-incomplete` row covers that listing in every verb, with `init` keeping its own wider
  case and its second slower path.

## Why

Asked whether an exit-0 short-count pytest collection was a stop, Designer-Jin read it as "a listing that fails for
a reason Jin cannot name" and said yes. That was wrong. Rule 13.1 lets only a failing test or a failing build stop
work. Here the tool said it ended well, and nothing in the code is shown to fail: the tool's count and its list
disagree. Rule 9.13 already named this for `init` (a listing that ended without listing its tests whole is
`listing-incomplete`), and cli's integration test held `init` to exit 4. `prove` had no word for it, which is how
the gap opened. Every verb now says the same.

## What it costs

Runners hands the short count back as `listing-incomplete`, not as a failed listing, in a fix-forward after squash
okylkzmw lands. `init` needs no change.
