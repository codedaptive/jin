# 0191: The JSON answer's rows and counts are Jin's contract

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on creator's #13491 (aimodel "ccjin prove returned an invalid proof", Dan
  `lib/dan/jin/proof.py`), with Orc's check of the code (#13496).

## What changed

- **Rule 9.6** gains the contract for `prove --json`'s rows and counts, as `cjin-report json.rs` builds them:
  - one row per test answered from a stored result, run, or left to run, and none for a test a receipt holds;
  - what `result_id` holds, and when it is `null`;
  - `unproven` only for a test left to run;
  - what `answered`, `ran`, `skipped` and `remaining` count, and that the rows add up to them;
  - exit 0 has nothing remaining and no refusal.

## Why

- **Two teams built to a contract only one of them had written.** Dan checks Jin's answer against its own §11, and
  Jin's spec had no text for these fields. When Jin's spec added runs that count for the call but are never kept
  (rules 11.8, 12.2), those rows got a real outcome and a `null` result id. Dan's check read every `null` row as left
  to run, and refused correct answers from aimodel's wide runs.
- **A second mismatch.** A skipped test has a row with a result id, but it is counted in `skipped`, not `ran`. Dan's
  bound "rows with an id ≤ ran + answered" fails whenever skipped rows outnumber the tests receipts hold.
- **Jin owns its output.** The answer is Jin's, so Jin's spec states it and Dan's §11 cites it. Jin never makes up an
  id for a result it did not keep, because a result id names something in the store.

## What it costs

Nothing in Jin: this is what it already writes. Dan's reader changes to these rules.
