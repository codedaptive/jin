# 0193: A Cargo test target behind required features

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Orc-Jin's #13513 (creator #13510, moot GLK; runners building (a) in #13511). It
  takes option (a), and places the rule in 11.7 (runners) rather than section 8.

## What changed

- **Rule 11.7** gains a paragraph on Cargo test targets that name `required-features`.
  - A test target whose required features its package does not turn on by default is not a test target of the run,
    as `cargo test` leaves it out. It is not listed, built or run, and it is never a fault.
  - Jin uses no feature options of its own.
  - The output says once how many test targets were left out this way, and names them.
  - As with ignored tests, a test left out this way does not count as having no result, and no receipt counts it.

## Why

- **Do what the repository's own test command does.** `cargo test` with no options skips such targets without
  complaint. Jin runs what the repository declares, and features are part of that declaration. Exit 4 told the user
  a tool failed when nothing had.
- **Not (b).** Building with a target's features changes the build for every other test in the package, and can fail
  or change results the repository never chose to test together. Jin would be choosing a configuration on the
  repository's behalf.
- **Not (c).** A switch is a setting nobody needs until they do. The repository already has the switch: its default
  features. A team that wants those tests run turns the feature on by default, or runs them itself.
- **Not silent.** A test that never runs because of a feature gate must not vanish from view. Saying it once per
  call, as rule 6.9 does for ignored tests, keeps it visible without making it anyone's failure.

## What it costs

Tests behind non-default features are never proven by Jin. That is the repository's choice, and the output names it.
