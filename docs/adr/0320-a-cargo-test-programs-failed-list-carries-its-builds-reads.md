# 0320: A Cargo test program's failed --list carries its build's reads

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-runners (#42210, tnwqzmyt#2). Bob may overturn it.

## What changed

- **Rule 11.6:** a Cargo test program whose `--list` fails, after its build succeeded, is kept with the reads of the
  traced build that made it, under the failed-build exceptions. A `harness = false` target's failed `--list` is never
  kept.

## Why

11.6 keeps a failed listing only with the reads Jin saw it make. Jin runs a test program's `--list` untraced, so read
literally, no failed `--list` could ever be kept. That reading is too strict for the standard harness. Its `--list`
runs no test body: the output depends only on the program, and Jin saw what built the program. Those build reads are
the listing's reads. A `harness = false` target has no harness: `--list` runs the target's own `main`, so what it
read is unseen. That is exactly the case the rule keeps out.

## What it costs

The cargo runner keeps a failed `--list` only for a target that uses the standard harness. It already knows which
targets set `harness = false`.
