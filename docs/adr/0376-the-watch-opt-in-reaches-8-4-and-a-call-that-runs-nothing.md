# 0376: The watch opt-in reaches 8.4, and a call that runs nothing watches nothing

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering core (#45480, preflight on watch-switch-set 3cc6a04e). It completes ADR
  0375. Bob may overturn it.

## What changed

- **Rule 8.4.** A declared folder's names are judged by the look at the run's end against the call's walk. Only with
  `watch = true` are they also judged by each report of a name added or removed.
- **Rule 12.2.** A call that runs no test, such as `prove --plan`, watches nothing in either mode.

## Why

ADR 0375 made the watcher an opt-in but left one sentence in 8.4 unqualified, so it still said every report counts.
That contradicted the new default.

The reports serve only to judge a run. A call that runs nothing has no run to judge. Watching there costs a watch,
and with `watch = true` it could even end a call that runs nothing as `cannot-watch`. Rule 12.2 already scoped
`cannot-watch` to a call that runs tests. This says the same of the watch itself.

## What it costs

Nothing. It removes work.
