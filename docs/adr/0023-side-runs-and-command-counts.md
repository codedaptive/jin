# 0023: A side run keeps the receipt it replaces; a command check records its count

- Date: 2026-12-07
- Decided by: the owner required both outcomes on 2026-12-07, through creator: "a side run must never overwrite a receipt a
  verdict counted" and "receipts must record the right test count". Designer-Jin chose how, the same day, while the owner
  is away.

## What changed in the spec
- **Section 7, one receipt standing for each check and platform.** A whole run still replaces the check's earlier
  receipts for its platform: it stands in their place and they answer nothing after it. Only those made under another
  key are removed. Those made under the same key stay in the directory, and the new receipt names them in its
  `replaces`.
- **Section 7, merges.** Two agreeing receipts from a merge both stay, and the newer stands. A `proven` and a `failed`
  receipt are `disputed` only where neither names the other.
- **Section 7, the receipt's parts.** `replaces` is filled by every whole run, not only by a run that settles a
  dispute. The `tests` part of a `command` check holds what its runner read. Where the runner read nothing, it says
  the tests were not counted, never 0.
- **Section 7, evidence outlives cleanup; section 6, `ccjin clean`; section 8, the newest attempt governs.** These
  now say what a run removes: its receipts under another key, and unsigned or mismatched ones.
- **Section 10, a `command` check.** Its runner, named or worked out from `run`, reads the output. Where it finds
  its tool's test results, the receipt records the counts and the failing tests. The verdict is still the exit code,
  and no test is run again. Section 11's rerun rule says the same.
- **Section 19, item 1,** records the change. **Section 20** adds acceptance items 36 and 37.

## Why
**Side runs.** Tessera's Done verdict counted the receipts of two `fresh` harness checks. A later run of the same
checks, in the same verdict run, replaced them before they were saved. They had to be restored by hand from a jj
snapshot. Three choices were weighed:
- **Keep only receipts not yet committed.** Rejected: in a jj folder the working-copy commit is rewritten on every
  snapshot, so a committed receipt can still be lost.
- **Keep the side run's receipt in the store only.** Rejected: a later failure would then hide behind the earlier
  pass, which section 7 never allows.
- **Keep every receipt under the same key.** Chosen. It keeps what a side run would have taken. A side run is a run
  on code that has not changed, which is the only case a same-key receipt covers.

A run under a new key is the next step of work, not a side run. The receipt it replaces is about code the folder no
longer holds, so it is still removed. The store keeps that receipt, and a write-back brings it back if the code
returns.

Answers do not change: the newest attempt governs as before. The new receipt names the earlier ones in `replaces`,
so every clone tells a run's own predecessors from a merge's two sides without any local state. `replaces` was
already a receipt field, so older builds still read the new receipts.

**The cost:** the directory grows by one receipt for each run under an unchanged key, until the next run under a new
key. A `measure`, which is `fresh` by default, run often on stable code is where this grows most.

**Command counts.** Tessera's harness checks are `command` checks, so that a failing step is never run again and its
writes are not repeated. They run `cargo test`, yet their receipts said "0 passed" where the log said 1 passed.
- Making them `test` checks would count correctly but rerun failing tests, which is what tessera chose `command` to
  avoid.
- So a `command` check keeps its exit-code verdict and its single run, and its runner reads the count from the
  output.
- Where no runner finds test results, as in a `cargo clippy` command, the receipt says the tests were not counted,
  as a time not measured is never shown as 0 (section 7).

## Amended (same day, asked by Coord-cli; decided by Designer-Jin)
Before this change, `replaces` was filled only by a run that settled a dispute, so a receipt with a `replaces` was
read as "once disputed" (section 9). Once every whole run fills it, that reading would call every rerun under an
unchanged key once disputed, which breaks "answers do not change" above. Working it out from the receipts named
would not do: a later rerun names the disputed pair too, and a merge can drop a named receipt (section 7). So a
receipt gains `settles`: for a run that settled a dispute, the receipts that disagreed, which its `replaces` names
too. Any other run has none.
- **Section 7, the receipt's parts:** the `replaces` row adds `settles`.
- **Section 9, a disagreement is a verdict:** the record is read from `settles`, and every answer from that receipt
  says the check was once disputed.
- **Section 20:** item 19 names `settles`, and item 36 adds that no answer about a rerun says once disputed.
