# 0097: A stop signal to Jin ends what it started

- **Date:** 2026-12-18
- **Decided by:** Orc-Jin scheduled it as a fast fix (the owner 14:5x, creator #11336: every fault in parallel). It is the
  first of five candidates from the owner's nextest study (creator #11456; moot 932c6a1b). Designer-Jin wrote the rule.
- **Amended 2026-12-18** by the agreed nextest study (creator #11556; moot e46baa13). In 10.10, the grace is 2
  seconds from the first signal, as the traced-run grace in `cjin-tracer-procio/src/lib.rs:71` already is, and a
  program started after the signal was received is stopped as any other. Rule 10.2 now says a run without
  `--within` continues until it ends or the caller stops it. Exit 5 stands.

## What changed

Rule 10.10 gains a paragraph. When Jin itself is told to stop, it stops its runs as it stops a test:
- **The signals:** Ctrl-C, `SIGTERM` or `SIGHUP`; on Windows, Ctrl-C, Ctrl-Break or its console closing.
- **What it ends:** every run in progress, with every process each one started. It launches nothing more.
- **What it keeps:** what finished, and no receipt from a stopped run. A stopped test is not an error.
- **How it ends:** it exits 5, as a call that `--within` stopped. A second signal kills what still runs at once.

## Why

- **The gap.** Rule 10.10 covered only a test Jin stops for its own limit or for `--within`. The code at c975d940 has
  no handler for a signal sent to Jin: procio signals only Jin's children. So a test in a process group of its own
  kept running after Jin was stopped.
- **The product rule.** Jin removes what it started and nothing else, and a run that is killed leaves no half
  receipt. A signal is how a person or a caller's deadline stops Jin, and house rule 3 gives every wait one.
- **Exit 5, as `--within`.** In both cases the caller stopped the work before it was done, and the same command
  finishes it.
- **The second signal.** People press Ctrl-C again when a stop seems slow. Killing at once keeps the promise that
  nothing is left running, where the other way out, killing Jin itself, would break it.

## What it costs

- A stop waits for the grace that each run's processes get after `SIGTERM`, unless a second signal cuts it short.
- `SIGKILL` cannot be caught. A Jin killed that way leaves what it started, and rule 10.14 clears any mark it left.
