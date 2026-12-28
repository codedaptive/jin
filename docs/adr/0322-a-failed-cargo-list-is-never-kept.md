# 0322: A failed Cargo --list is never kept

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-runners (#42250). Bob may overturn it.
- **Replaces:** ADR 0320's split between the standard harness and `harness = false`.

## What changed

- **Rule 11.6:** a Cargo test program whose `--list` fails after its build succeeded is never kept, whatever its
  harness. ADR 0320 kept it with the build's reads under the standard harness, and that is withdrawn.

## Why

ADR 0320 assumed the build's reads decide a standard-harness `--list`. They decide the program, but the program
built, so they did not decide the failure. A `--list` that fails after a good build fails as the program runs: a
library the system loads, the environment, code that runs before `main`. Jin runs `--list` untraced and sees none of
it, which is the case 11.6's "reads Jin did not see" keeps out, whatever the harness.

To build 0320, Jin would also have needed each target's harness flag. Cargo reports it nowhere (`cargo metadata` and
the build messages leave it out), so it would have meant reading every package's `Cargo.toml` for a split that buys
nothing. Keeping a failed `--list` saves little: the next call's build is already done, and a fresh `--list` is quick.

## What it costs

A root whose test program cannot list is listed again at each call until it lists, at the cost of one quick `--list`.
The cargo runner keeps a failed build (traced, 11.6) and never a failed `--list`; it needs no harness flag.
