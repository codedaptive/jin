# 0171: A forgotten result is never kept

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Coord-store's note in #13035, writing down a ruling given to store in #12804.

## What changed

- **Rule 12.5 has a new sentence.** A result `forget` cleared is kept by none of 12.5's reasons: not by a receipt
  that rests on it, and not by a live branch or folder.

## Why

- **The ruling was given, and the spec did not say it.** In #12804 store asked whether a forgotten result under a
  receipt is kept. The answer, from 4.3, 4.19 and 9.27, was no, with no spec change. That left 12.5's third bullet
  reading as if a receipt keeps every result it rests on. The code at `f120144f` follows the ruling. The text should
  too, so the next reader does not have to rebuild the answer.
- **`forget` means the next `prove` decides afresh (9.27).** A result kept after that would answer for the test
  again, and the forget would have done nothing.

## What it costs

None. The code already does it.
