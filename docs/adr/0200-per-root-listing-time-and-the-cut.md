# 0200: Per-root listing time, and what a cut call leaves

- **Date:** 2026-12-21
- **Decided by:** Designer-Jin, on Orc and runners (#17731 to #19097), Kong via cli (#19026), Coord-cli (#19534,
  #19762, #19787, #19883) and core (#19588, #19642, #19720). Bob approved landing it on 2026-12-21 (creator #19893).

## What changed

- **Rule 10.6:**
  - A build has its own deadline. A build made during listing, and Cargo's build before listing, are builds whose
    compile is off the listing clock. The bound, not the build, ends a build cut by `--within`.
  - A root's listing time is the time of the learn-calls made for it, whether it is listed or its tests are stored.
    A call that serves several roots counts in full for each and is never cut at one root's remaining time.
  - Past `[limits] build`, a root is `listing-timeout`, and the other roots go on.
  - A Cargo root's workspace is the nearest `[workspace]` above it. Each root holds the packages under its own folder
    and gets the answer Cargo gives for its own manifest.
  - **A cut listing:** at the end, each root is listed (the store holds its whole listing) or not listed (work not
    done, exit 5, never a fault).
- **Rule 10.5:**
  - Progress is a saved finished test or a saved whole listing, and reading a kept listing is not progress.
  - `no-progress` is the bound's rule only, so a told stop exits 5.
  - One bound line names the work left in at most three kinds.
- **Rule 10.8:** a program keeps open the caller's jobserver files and no other file Jin holds.
- **Rule 10.10:** a run Jin would start after a stop is not started. It is named as work left, not as a run ended.
- **Rule 10.12:** the 2-second grace covers handing a program the rest of its input as well as reading its output.
  Input not taken by a program that exited 0 is a call that did not read all it was given.
- **Rule 10.13 and 13.1:** recording one test run (hashing, attributing reads) has 60 seconds. Past it, the call ends
  as the new tool fault `record-timeout`.
- **Rule 9.13:** `init` gives `listing-timeout` for a root past its deadline. `listing-incomplete` is only for a
  listing that ended unwhole.
- **Replaces** ADR 0122's one shared listing deadline.

## Why

- **One shared listing end** let one root's hang spend another root's time, against "the other roots go on". A
  deadline per learn-call would let one root's listing run for many times 6 minutes.
- **Learn-calls on stored roots had no deadline.** One aborted a whole call.
- **A repeat of a cut call must get further** (10.5), and the report must name the roots the next call still has to
  list.
- **A stop is read from how a run ended, never from text a child wrote.** A `cargo metadata` failure whose output held
  Jin's stop phrase exited 5 instead of 4.
- **A traced Cargo build lost the caller's make jobserver** and ran unbounded.

## What it costs

A workspace's `cargo metadata` counts against every root it serves, so a slow one can time out several roots at once.
