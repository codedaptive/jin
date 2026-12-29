# 0353: The store lines turn on what a save would keep

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering core (#43372, #43533; Kong sev 2 on save-clause-set). Bob may overturn it.

## What changed

- **Rule 7.8** says once what decides between `store not ready, nothing run` and `store not ready, results not
  kept`: whether something finished that a save would keep, never whether a test launched. That is a finished test's
  result, apart from those Jin keeps none of by design (one that read a file git does not track, a learning run's
  first result), or a receipt the call would write, which may need no launch.
- **Rule 7.8's bound and told line** says neither clause when nothing such finished, and says "not kept" once any save
  of the call failed, whatever a later save did.
- **Rules 5.5 and 12.3** point to that one test instead of saying "after launch".

## Why

The text turned on the launch, which answered wrong both ways. A call that launched tests the bound cut before any
finished had lost nothing, yet "results not kept" said it had. A call with a receipt to write and no launch at all
lost that receipt when the save failed, yet "nothing run" hid it. Designer #43373 ruled the gate is saveable work and
core built to it (f9e0dadb). The rule had been refined four times in mail (#43175, #43206, #43331, #43373); this puts
it in the SPEC in one place.

## What it costs

A call that launched tests and finished none says `nothing run` though tests started. The size line and the run count
still say what started.
