# 0401: A call asked to run no test watches nothing

- **Date:** 2026-12-30
- **Decided by:** Designer-Jin, taking Kong's two wording notes on ADR 0400 (via Orc #46172). Applies to 2.1.x. Bob
  may overturn it.

## What changed

- **Rule 12.2, the `watch = true` paragraph and "Which calls watch".** The words "a call that runs no test" and "every
  call that runs tests" become "a call asked to run no test" and "every call asked to run tests". The `cannot-watch`
  sentence changes the same way. The reports now
  serve to judge the runs of a call that runs tests, and the listings those runs need.
- **Rule 12.2, "The settle window".** Jin starts taking reports before the first run or listing it judges, and goes on
  taking them while every run and listing goes on.
- **Rule 10.13, the settle row.** Jin judges the call's runs and listings, as 12.2 now says.

## Why

ADR 0400 fixed whether a call watches by what was asked, but left the older sentences saying "runs no test". Read
beside the new sentence, "runs no test" could mean a `prove` that finds no test to launch, which is the call 0400
says still watches. The settle row and the window's opening still spoke of runs alone, although 12.2 now judges
listings too. These are the same kind of drift that ADRs 0394, 0395 and 0397 fixed: a rule changed in one place
while the general sentences kept the old one.

`prove --plan` writes nothing (rule 9.5), so it has no listing to settle. That makes "asked to run no test" the right
line to draw.

## What it costs

Nothing beyond the words.
