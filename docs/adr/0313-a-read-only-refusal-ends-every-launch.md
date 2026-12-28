# 0313: A read-only refusal ends every launch

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Orc-Jin (#41700, refusal-shuts-permit, Kong on runners' re-carry). Bob may
  overturn it.

## What changed

- **Rule 15.14:** among the faults that end every launch, a store that cannot take a result now also covers a store
  that refused a write because Jin opened it read-only, though its reason is `internal`. It ends every later save in
  the call as well.

## Why

Designer-Jin's #41567 made a read-only refusal the tool fault `internal`, not `store-not-ready`, and said shutting the
permit made no difference, since only `--plan` and `proven` open the store read-only and they launch nothing. Runners
read that as leave the permit open, and Kong held it. A rule should hold where the case can happen, not where it
cannot: if a call that launches ever met a refusal, every result it saved would meet the same refusal. A failure ends
exactly the work that would meet it again, so it ends every launch and every save. 15.14 sorted faults by reason,
and `internal` alone would have given "its runner".

## What it costs

Runners keeps shutting the permit on a read-only refusal and stops later saves, and its answer of what a fault ends
gives "every launch" for it. That answer cannot come from the reason word alone, since `internal` also names faults
that end only their runner.
