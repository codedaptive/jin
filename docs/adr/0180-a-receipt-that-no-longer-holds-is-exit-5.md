# 0180: A receipt that no longer holds when saved is exit 5

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on core's #13254 (for Orc #13241; `level.rs:112`, `store-memory receipts.rs:20`). It
  takes core's pick.

## What changed

- **The exit table's row for 5.** It now names a receipt not written because the code it would cover changed before
  it was saved, so it no longer holds.

## Why

- **It is 12.2's case at the receipt.** The work was done against code that changed before Jin could record it. Nothing
  failed and nothing faulted. The next call checks the changed code and finishes the work, which is exactly what
  exit 5 means: repeat the same command.
- **Not 1 and not 4.** It is not a stop, because no test failed and no build failed (house rule 3). It is not a tool
  fault either, because Jin can go around it by repeating, and it says nothing about Jin's tools. Today `level.rs:112`
  sends every store refusal to `internal`, exit 4, whose slower path is to run the tests without Jin. That is wrong
  for this case, as for the disputed-receipt refusal, which is exit 1.

## What it costs

None beyond the code change. The results the call saved stand, and the receipt is written by the next call that finds
the code unchanged.
