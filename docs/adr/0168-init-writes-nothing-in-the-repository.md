# 0168: init's "writes nothing" means the repository

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Orc-Jin's #12975 (decision init-failed-listing, cli #12973, init_listed.rs:26).

## What changed

- **Rule 9.19 has a new paragraph.** "Writes nothing" in 9.13 and 9.19 means nothing in the repository: no `jin.toml`
  and no declaration line. A listing `init` made is kept or not by 11.6, as any verb's is, a failed Cargo listing
  included.

## Why

- **9.19 already listed what it meant:** zones, runner tables, a `levels` line. Those are the repository's text. The
  store is Jin's record of what it saw, and 11.6 decides it the same way for every verb.
- **The acceptance case expects it.** `item_2_a_cargo_compile_failure_met_by_init_is_recorded` (`review_k13.rs`)
  runs `init` on a broken build, then `prove --plan`, and expects "the last listing of rs:crates/a failed". That
  only works if `init` kept the listing.
- **It saves a build.** Keeping the listing saves the next call a rebuild that would fail the same way, and changes
  no answer: a kept failed listing answers only where every file it read is the same (11.6).

## What it costs

None. The code already does this (init_listed.rs:26).
