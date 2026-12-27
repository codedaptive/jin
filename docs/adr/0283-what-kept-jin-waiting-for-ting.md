# 0283: What kept Jin waiting for Ting

- **Date:** 2026-12-27
- **Decided by:** Designer-Jin, answering Orc-Jin (#38576). Bob was away and may overturn it.

## What changed

- **Rule 7.7** says the `<state>` that ADR 0282 added to the Ting wait's bound line is what held the wait in the last
  answer Jin judged not ready: each field that held it with its value, as Ting gave it, in the order 7.7 judges them;
  `no state` when Ting gave no answer.

## Why

"The last state Ting gave" was read as Ting's index state alone, which can say `complete` while pending changes kept
Jin waiting, so the line would tell the user the opposite of why they waited.

## What it costs

Edges carries the fields that held the last not-ready answer, not one state field; core prints them.
