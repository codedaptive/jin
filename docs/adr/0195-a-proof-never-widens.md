# 0195: A proof never widens; ccjin prune; a left-out test is never proven

- **Date:** 2026-12-21
- **Decided by:** Bob. His order of 2026-12-20 (creator #17088, #17092, #17141, #17365: no full-width runs). He
  approved landing this text on 2026-12-21 (creator #19893), and picked (b) for J-NO-TING: with no Ting installed,
  `prove` runs wide and says so, but an installed Ting that is not ready still stops it. Designer-Jin wrote the text
  from its rulings to the lanes since 2026-12-20.

## What changed

- **Rule 7.8 is replaced.**
  - When Ting is not ready, or the store cannot be used, `prove` waits once, up to 300 seconds and never past
    `--within`. Then it stops, having run nothing. It ends as the tool fault `ting-not-ready` or `store-not-ready`
    (exit 4).
  - A store that fails after tests have launched keeps nothing, and the call never exits 0.
  - Only `--full` runs everything.
  - The one wide run left is the run with no Ting installed, said as `full set, Ting not installed`.
- **Rule 7.7 is rewritten.**
  - Ting's version is checked first.
  - `prove` asks Ting to catch up once with `ccting sync`, or `ccting index` when Ting recommends a full reindex. Both
    happen inside the one wait.
  - Not-yet states, Ting's layer states and idle are defined.
  - An answer Ting cuts short is asked again, split by folder.
  - "Nothing indexed under the folder" is Ting not ready, for every later question.
  - The listing's own fault comes first.
- **Rules 7.1 and 7.3** follow from 7.7 and 7.8. **Rule 2.10's** shared-zone line now applies only when no Ting is
  installed, as does rule 14.1.
- **Rule 12.3:**
  - A store Jin cannot use as a whole stops the call and never widens it.
  - A store that was only slow gets one more window, then is still pruned before the call ends.
  - A damaged record is never a fault.
  - The read-deadline row in the bounds table follows.
- **Rule 4.9:**
  - A picked test whose inputs a sparse folder does not hold is never proven by the call.
  - Its node gets no receipt, and the call ends as the new tool fault `left-out` (exit 4) unless a test fails.
  - A receipt that a full checkout wrote still answers.
  - Rule 4.6 drops the sparse cause from partial receipts.
- **Rule 5.5:** a full run is labelled by its `--because`. A Ting that is not ready is feedback, and a store that
  cannot be used ends the run as `store-not-ready`.
- **Rule 9.1:** every call names each fault it met, whatever it exits with. A stop ends on its own line.
- **Rule 9.28:** a stored output that `show` cannot decode is named as missing, and `show` exits 0.
- **Rule 9.29, new:** `cjin prune` applies rule 12.5 to the whole store, then compacts the store's file.
- **Rule 13.1:**
  - Rows `store-not-ready` and `left-out` are new.
  - `ting-not-ready` now covers `prove`.
  - `usage` covers a given `--base` that git says is no commit.
- **Rule 13.5:**
  - Faults are written under `--full` too, at the program's edge.
  - The time of a line is when the fault was met.
  - `store-unusable` is withdrawn: every store Jin cannot use is `store-not-ready`.

## Why

- **Wide runs filled the fleet's queue.** Slow 10-16 GB stores and lagging Ting indexes turned 10-test proofs into
  10,000-test runs, which held the queue for 2 to 6 hours. A 60-120 second read must never do that. Waiting once and
  stopping costs one call. Widening cost the fleet.
- **Stores grew because pruning ran only in a call that saved.** A slow store never saved, so it never shrank.
  `prune` and the prune after a slow read break that loop.
- **A left-out test was proven by nothing.** A sparse Dan folder answered exit 0 "holds with no test" with all 1,399
  of its tests left out.
- **Jin stays useful alone.** With no Ting installed there is nothing to wait for, and the product rule "useful
  alone" keeps the wide run for that one case (Bob, J-NO-TING (b)).

## What it costs

A caller whose Ting or store is not ready now gets exit 4 and must rerun once they are ready. Before, it got a slow
green. A sparse folder can no longer prove a node whose tests it does not hold.
