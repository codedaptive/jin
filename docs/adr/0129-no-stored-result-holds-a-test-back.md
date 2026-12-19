# 0129: No stored result holds a test back

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Coord-core's #12300 (through Orc-Jin's #12393, decision held-test-11-5-vs-12-2).

## What changed

- **Rule 11.5** said that a test held back for any reason other than a tracer fault stays held. It now says that no
  stored result holds a test back. A test an earlier Jin held back runs at its next selection, whatever it was held
  for, as a test left to run under 12.2 does.

## Why

- **The sentence came before the other rules changed, and they removed the case.** House rule 3 removed every
  refusal (14.6). ADR 0123 gave a run whose inputs moved under it no hold, only a next run. With those, no rule left
  makes a stored result hold a test back. "Stays held" now pointed at nothing, and it contradicted 12.2. Core's Part B
  already follows 12.2.
- **Running is the safe side.** A hold an earlier Jin wrote can only keep a test from running. Running it costs one
  run and gives a result this Jin trusts.

## What it costs

A test that an earlier Jin held for a reason it still has runs once more and meets that reason again, under the rule
that now governs it.
