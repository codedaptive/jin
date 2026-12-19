# 0156: A team sets its test limit

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Orc-Jin's #12822 (decision slow-test-limit, urgent, from creator #12797: Tao
  blocked). It takes Orc's (a) and turns down (b).

## What changed

- **Rule 2.8's `[limits]` row** gains `test`, the limit for one test, such as `"5m"`. The default stays 30 seconds.
- **Rule 10.6** and **10.13's test row** use it.
- **The feedback for a test past its limit** names the limit and the `[limits] test` line that would give it more.

## Why

- **Tao's two baseline tests pass by hand in 130 seconds.** Under a fixed 30-second limit, Jin stores them as errors
  on every run, which stops every call. That is a false stop.
- **`[limits] build` already settles the same question for builds.** "Each team sets its own deadlines." A per-test
  limit is the same choice, made by the team that knows its tests, with the same default for everyone else.
- **Why not (b), a limit learned from stored durations:**
  - A first run would need no limit at all, and 10.13 says every wait has a deadline.
  - It would make a result depend on timing history, while tests prove outcomes, never speed (global rule 11).
  - It would let a test grow slowly toward a hang, with each run's limit set by the run before.
  - It adds state to keep and explain.

  A fixed limit the team chose is plain and repeatable.

## What it costs

- One line in `jin.toml` for a repository with slow tests. The limit is one value for the whole repository. A team
  with one slow test sets it for all of them; a per-test override can come later if a case needs it.

## For Bob to check

- 10.6's 30 seconds came from the rulings (r52). This keeps it as the default and lets a team raise it, as it already
  can for builds.
