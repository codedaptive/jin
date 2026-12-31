# 0258: A reached ignored test is cleared under every key

- **Date:** 2026-12-26
- **Decided by:** Designer-Jin, on Coord-core's preflight for the S18 core fix (#35333). Bob was away and may
  overturn it.

## What changed

- **Rule 6.9 gains one sentence.** When a run without `--include-ignored` sees a change that would pick an ignored
  test, Jin clears every result stored for that test, under every key and whatever its outcome, a pass included. This
  is not `forget` (rule 9.27): it judges no answer and does not ask which keys hold.

## Why

- **Rule 6.9 already said the stored result no longer answers from then on.** It did not say how, so the clearing
  was read as `forget`, and a fix was ordered to pass it only the keys that hold, as `forget` does.
- **`forget`'s judgement would leave the wrong result answering.** `forget` never clears a pass. A change Ting is
  sure reaches the test need not touch any recorded read, so the pass's key can still hold; under `forget`'s rule
  that pass would answer the next run with `--include-ignored`, though the change was seen and never tested.
- **Clearing too much is safe.** A cleared result that would not have answered costs only a rerun, the same
  reasoning rule 9.27 gives for clearing every error and dispute.

## What it costs

A reached ignored test runs again at the next call that includes ignored tests, even where an older result under a
key that no longer holds would have answered had the code gone back. Ignored tests run only when asked for.
