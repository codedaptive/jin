# 0241: a later stale answer may use the call's one catch-up

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin, answering Coord-core #25728 (#25733) for Orc #25517 (await-ready-left-out, an M18
  blocker), where Kong found the order outside rule 7.7 as written.

## What changed

- **A call catches Ting up at most once.**
- **A later question may use that one catch-up.** If the start needed no catching up, a later question of the run
  that says files are stale or pending gets the one sync. Then Jin asks it again.
- **The same one wait bounds it.** The wait starts at the first question, lasts at most 300 seconds, and never runs
  past `--within`.
- **Otherwise nothing changes.** If the call has already caught Ting up, a later stale answer is Ting not ready, as
  before.

## Why

- **Ting can turn stale between questions.** An edit made after the first status shows up in a later answer. Before
  this change the call stopped there with nothing run, even though one sync would have answered.
- **The bounds are already the spec's.** One sync per wait, one wait per call, and every question before the first
  launch (rule 7.8). A later catch-up inside those bounds widens nothing and launches nothing early.
- **No more than that.** A second sync could chase a tree that keeps changing. One sync, then stop, keeps the call
  bounded.

## What it costs

- **Some calls take longer before they stop.** That is at most the rest of the one wait.
- **The catch-up has to honour the bound.** Edges must give its catch-up the call's deadline, so the catch-up never
  runs past `--within`.
