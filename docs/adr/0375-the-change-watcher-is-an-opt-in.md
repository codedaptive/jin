# 0375: The change watcher is an opt-in

- **Date:** 2026-12-29
- **Decided by:** Bob, through creator (#45451, answering J-LATE-MARK). Designer-Jin chose the key and wrote the
  text, as Bob asked.

## What changed

- **Rule 2.8 gains an optional key, `watch`.**
  - `true` keeps the system's reports of changes, and the mark that closes them, during each run. This is an
    experimental mode.
  - Missing or `false`, the default, watches nothing while a run runs.
  - Any other value is `bad-config`.
  - Jin never falls back from `true` to the default.
- **Rule 12.2.** By default, Jin asks the system for no reports and makes no mark. It never ends a call as
  `cannot-watch` or for reports that came late. It learns what changed during a run from the look at its end and the
  run's trace. What 12.2 says of the reports, the mark, their deadline, `cannot-watch` and the late line holds only
  with `watch = true`. The look at the end of a run holds in both modes.
- **Rules 15.2 and 10.13, and the exit, fault and feedback tables:** the reports bullet, the mark's deadline row, the
  `cannot-watch` row, the late line's row and exit 5's late clause each say they hold with `watch = true`.

## Why

On macOS the closing mark arrived past its 5-second deadline in about 6 of 40 runs (core #45235). Each such run was
not kept and the call ended exit 5, so users repeated about one call in seven. Since ADR 0369, the look at the end of
every run dates each file read, folder listed and absent read's folder by change time. That catches every lasting
change without any report. The reports added protection only against a brief add-and-remove by another process in a
folder the run's own work explains. macOS already drops such reports silently, and ADR 0369 accepts that blind spot.

Bob ruled that stability comes first. Tracing, the fingerprints of inputs and what a test is built from, the end look
and correct invalidation all stay in every mode. The watcher is kept, unchanged, for a repository that asks for it.

## Why this key

`watch` is one top-level boolean, the smallest key that says what it turns on. Rule 2.8 refuses a key it does not
know, so the default must need no key. An existing `jin.toml` stays valid, and an older Jin meets the key only in a
repository that opted in. A new table would have cost more and said no more.

## What it costs

- By default, a brief add-and-remove of a name by another process, in a folder the run's own work explains, goes
  unseen. With the watcher that was already only best effort on macOS.
- The opt-in mode keeps every cost and fault it had: the late line, `cannot-watch` and the mark's temp folder.
