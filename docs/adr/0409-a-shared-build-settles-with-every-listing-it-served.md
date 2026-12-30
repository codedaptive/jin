# 0409: A shared build settles with every listing it served

- **Date:** 2026-12-30
- **Decided by:** Designer-Jin, on Kong's finding and runners' reading (#46644, Coord-runners' answer to Orc) and
  creator's note (#46655). Applies to 2.1.x. Bob may overturn it.

## What changed

- **Rule 12.2, what settling is.** A build that served the listings of several roots at once, as one Cargo
  workspace answer does (rule 10.6), was made by each of them. Its records settle with each such listing that is
  kept, and go only when none of them is.

## Why

Rule 12.2 said a build record settles with the run or listing that made it and goes when that one is not kept. Rule
10.6 already said a call that serves several roots counts in full for each root it serves, and one answer serves a
workspace for the whole call. So a shared build has more than one maker, and the rule did not say which one decides.

Settling the records with the first listing to settle loses them when that listing alone is not kept, though a kept
sibling rests on the same build. A listing that is not kept because a build input changed is not the only one: the
build's reads are inputs of every listing it served, so that change withdraws them all, and the records go with
them. A listing not kept for a reason of its own says nothing against the shared build.

## What it costs

A shared build's records wait until every root it served has settled. A lost record only costs a traced build on
the next call, never a wrong answer, so this is a fix of what is kept, not of what is answered.
