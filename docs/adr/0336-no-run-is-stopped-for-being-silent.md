# 0336: No run is stopped for being silent

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-runners (#42985, qxpkktpx#6). Bob may overturn it.

## What changed

- **Rule 10.6:** Jin never stops a test or a build for being silent. Only its own limit, the bound or a stop ends it,
  and one silent past its limit went past its limit.
- **Rule 15.3:** "a hang" is taken out of the reasons Jin stops a test process.

## Why

The tracer ended a silent test as hung once a window equal to its limit passed, and on the same sample it checked
the hang before the limit, so an idle test cut by its limit was stored as hung, not past its limit. Rule 10.6 gives
each test its limit and stores a test past it as its error; nothing in the SPEC lets Jin end a test sooner for
printing nothing. A separate idle window shorter than a raised `[limits] test` would end a test that was within its
limit; one at or past the limit can never decide first. So the window does nothing but harm, and the limit alone
decides. ADR 0018's idle window belongs to an earlier Jin and is not part of this SPEC.

## What it costs

A test that hangs runs until its limit, 30 seconds by default, before it is ended.
