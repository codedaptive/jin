# 0394: The older save sentences name the settle exception

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, on Kong's finding passed on by Orc (#45926). Applies to 2.1.x. Bob may overturn it.

## What changed

- **Rule 12.2, its opening.** Results are still saved as each run ends. Under a `[watch]` mode other than `"off"`,
  they are only kept for the call at that point, and are saved when the call settles them.
- **Rule 12.2, results before the deadline.** "Saves each run's results as the run ends, as in every mode" now reads
  that Jin keeps them for the call. Under these modes that is no save; they are saved only when the call settles them.
- **Rule 10.13, the `output-blocked` row.** Results are saved as each run ends, or, under a `[watch]` mode, when the
  call settles them. Either way this happens before the call writes its answer, so the same command can still answer
  from them.

## Why

ADR 0393 made settling the one save under a `[watch]` mode. Three older sentences still said, without exception, that
results are saved as each run ends. A builder reading any of them first would save at run end, which is exactly what
0393 rules out. Each sentence now names the exception itself.

The answer is written only after the call's runs are judged, because its exit-5 lines depend on that judgement.
Settling therefore already comes before the answer. The 10.13 row now says so, which keeps its promise true under every
mode.

## What it costs

Nothing beyond the words.
