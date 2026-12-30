# 0402: The settlement is a store promise

- **Date:** 2026-12-30
- **Decided by:** Designer-Jin, taking an advisory from cli's settlement seam lead (Coord-cli #46180, about Orc
  #46162's seam 934bb9d8). Applies to 2.1.x. Bob may overturn it.

## What changed

- **New rule 15.17, the settlement (store) to the procedure.** Under a `[watch]` mode other than `"off"`, every store
  keeps what a call hands it unsettled until the call settles it.
  - Until then, those records replace nothing, answer no other call, and are in no stored history.
  - The procedure decides what is withdrawn and when the call settles. The store judges no report, and saves in rule
    12.2's order.
  - What a call never settled is never saved.
  - The database and every stand-in behave alike, as the store's contract suite proves.
- **Rule 12.2, "What settling is".** It points to 15.17.

## Why

Section 15 is where each zone's promise to another zone lives, so that each lane builds to one contract and each
interface has one contract suite (house rule 6). The settlement became a seam between store and core with ADRs 0393 to
0396. Since then core passes the settlement as a parameter, store implements it in its database and its stand-in, and
cli forwards it. The seam has no section 15 entry yet.

The promise says only who does what, and it points to 12.2 for what settles and when. ADRs 0394 to 0401 kept fixing
places where one rule was stated twice and the copies drifted apart, so a promise that restated 12.2 would add one
more such copy. The single new claim is about who decides: the procedure, never the store, judges reports and decides
what is withdrawn.

## What it costs

The store's contract suite has to prove the promise against the database and the stand-in. Store's commit 2f17ec98
already runs a shared settlement suite (10 passed, 0 failed). Store will check against its own code whether that suite
covers build records and listing notes (ADRs 0396 and 0400).
