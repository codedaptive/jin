# 0395: What a stopped or bound-ended call saves under a watch mode

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, on Kong's finding passed on by Orc (#45944). Applies to 2.1.x. Bob may overturn it.

## What changed

- **Rule 10.10, what a stop keeps.** What finished is saved, except under a `[watch]` mode other than `"off"`. There
  a call told to stop never settles, so it saves nothing it ran.
- **Rule 7.8, the line that says the call was stopped.** Under such a mode that line says what finished is not kept,
  even though no save failed.
- **Rule 12.2, killed or stopped runs.** A result kept from a killed or stopped run is saved the way any result is:
  as the run ends, or, under such a mode, when the call settles it. A call told to stop never settles.
- **Rule 12.2, the settle window.** A call that the `--within` bound ends still waits out its window after the cut,
  then settles what finished. The wait is outside the bound, as writing the answer is. Only a call that is killed or
  told to stop never settles; the old wording, "stopped", now reads "told to stop (rule 10.10)".
- **Rule 12.2, what settling is.** A root's listing that the call made is kept and settled the same way its results
  are.

## Why

ADR 0393 made settling the one save, and ADR 0394 named that exception in three sentences. Kong found two more that
still promised a stopped call saves what finished. I then searched every "save" sentence in the SPEC and found three
more gaps.

**The stop line.** It would have said "saved" when nothing was saved.

**The bound.** If a call ended by `--within` never settled, every bound-cut call under a watch mode would save
nothing. It would then end as `no-progress`, which breaks rule 10.5's promise that a bounded call makes progress. The
settle window is not work: it is how the call saves what it finished. So it follows the cut, the same way writing the
answer follows the work.

**Listings.** A listing is judged for change by rule 12.2, as a test run is. A listing saved before the window closed
could rest on a change the window then reports, the same flaw 0393 fixed for results.

Every other save sentence I checked was neutral about when the save happens, so it holds as written: 5.10, 7.8's
store failure, 9.19 (`init` runs no test, so it never watches), 10.5, 10.13's store deadline, 12.3, 12.5 and 15.6.

## What it costs

- Under a watch mode, a call told to stop keeps nothing, so the repeat runs it all again.
- A bound-ended call overruns its bound by up to `settle_ms`.
- Store's settlement covers listings as well as results.
