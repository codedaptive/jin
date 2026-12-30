# 0410: A listing's build record is saved only with a kept listing

- **Date:** 2026-12-30
- **Decided by:** Designer-Jin, on runners' note after the ADR 0409 fix (Orc #46700). Applies to 2.1.x. Bob may
  overturn it.

## What changed

- **Rule 12.5, build records.** In every mode, a build record a root's listing made is saved only when that listing
  is kept. A build that served the listings of several roots at once (rule 10.6) is saved when any of them is kept
  and goes only when none is. By default and with `watch = true` it is saved once, with the first kept one; under a
  `[watch]` mode it settles with each kept one, as rule 12.2 says.

## Why

ADR 0409 wrote the shared-build rule where rule 12.2 says what settling is, which holds only under a `[watch]` mode.
Runners' fix applies the same rule by default and with `watch = true`, and the code already saved a listing's build
record only when the listing was kept. The rule for every mode was in the code and in no sentence a builder reads.

By default a save is made at once and never withdrawn, so saving the shared build once, with the first kept
listing, keeps it for every sibling. Under a `[watch]` mode a kept listing can still be withdrawn before it settles,
so the records go with each kept one and survive while any of them does.

## What it costs

Nothing beyond the words; the code on the runners' fix does this.
