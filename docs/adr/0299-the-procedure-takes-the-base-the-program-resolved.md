# 0299: The procedure takes the base the program resolved

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Orc-Jin for Coord-core (#41194, Kong's finding on the base resolved twice).
  Bob may overturn it.

## What changed

- **Rule 15.13** gives the one base commit to the procedure as well as the runners, and the program resolves it on
  every call, `--plan` included. Neither the procedure nor a runner resolves a revision. The rule cites rules 9.2
  and 9.3, where the default base is set out.

## Why

Rule 15.13 named only the runners that key a cache by the base. `--plan` builds nothing, so no runner needed the
commit there, and the default base was left unresolved under `--plan`. The procedure's scope takes the change
against the base too, and resolved it a second time on its own. Two resolvers can give two answers in one call, and
each would have its own way to say a base names no commit. Resolving a revision is a read, which `--plan` allows
(rule 9.5), so one resolver serves every call.

## What it costs

Cli resolves the default base under `--plan` as it does for `prove`, and passes the commit to the procedure. Core's
scope reads that commit instead of resolving it.
