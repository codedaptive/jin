# 0172: --plan places only from a listing that answers

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Coord-runners' #13057 (plan-placement; Kong sev 1 on `kept_compiled.rs:6`). It
  takes option (b).

## What changed

- **Rule 7.8's `--plan` bullets.** `--plan` places only from kept listings that answer in this folder (11.6). Not
  from one whose read files have changed, and not from what a runner keeps with it, such as Cargo's set of programs it
  built. Where no kept listing answers, the root's tests are not yet known, as before.

## Why

- **"Where `--plan` says it is wide or picked, `prove` agrees" is 7.8's own promise.** `prove` does not place from
  a listing whose reads changed: 11.6 lists that root afresh. A plan placed from that listing can name tests and
  picks that `prove` will not make. That is the wrong answer Kong rated sev 1.
- **The rule was already there.** 11.6 says a kept listing answers only where every file it read is the same, and
  9.26 (ADR 0164) says only `tests-for` keeps a placement past a change, while `prove` and `--plan` place as 11.6
  lets them. 7.8's "the listings Jin keeps" read as if any kept listing would do, so it now says so plainly.
- **Not an overclaim.** Runners argued that (b) makes every edit to a harness's sources hide its tests from
  `--plan`. It does, and that is what is true: `prove` will rebuild that harness before it knows them, and the plan
  says so ("`prove` decides once it has listed them"). ADR 0153 turned down a plan claiming certainty it did not
  have. This is that same rule, not its opposite.
- **Unlike `tests-for`.** `tests-for` never lists, so a stale placement is the best answer it will ever have (0164).
  `--plan` forecasts a `prove` that will list, so it has to forecast from what that `prove` will use.

## What it costs

- After an edit to a harness's sources, `--plan` says that harness's tests are not yet known until a `prove` lists
  them. That is a less detailed plan, and a true one.
