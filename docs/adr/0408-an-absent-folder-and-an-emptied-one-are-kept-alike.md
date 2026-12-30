# 0408: An absent folder and an emptied one are kept alike

- **Date:** 2026-12-30
- **Decided by:** Designer-Jin, on core's wording request (#46587) and Kong's note on the watch scope, both through
  Orc (#46647). Applies to 2.1.x. Bob may overturn it.

## What changed

- **Rule 12.2, how a listing is kept.** A folder that is not there, and a folder below the repository's top with no
  names left once the walk passes over the others, are kept alike, as no listing, so one becoming the other is no
  change. The top folder with no names left is kept as the digest of no names, since it is always there.
- **Rule 12.2, which calls watch.** Only `prove` runs tests today, so the scopes `"prove"` and `"all"` serve it alike,
  and `[watch.prove]` still sets its `mode` and `settle_ms`.

## Why

A listing is the digest of the names the walk keeps. A folder holding only names the walk passes over and a folder
that is gone differ by no name the walk keeps, so telling them apart would withdraw a run over a name no rule counts.
A folder that held kept names and is now gone, or the reverse, still differs, and is still a change. The top folder
cannot be gone while Jin runs, so its empty listing is the digest of no names. The code on develop-2.1.x already does
this; the rule now says it.

`"all"` names every call asked to run tests, and `prove` is the only one, so no other call reaches the table's mode.
The code had a branch for a call that never comes; it goes, and the rule says what the two scopes mean today.

## What it costs

Nothing beyond the words, and the removal of an unused branch in `cjin-cases`.
