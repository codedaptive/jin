# 0019: `ccjin show` gives its exit codes in one order

- Date: 2026-12-07
- Decided by: Designer-Jin, 2026-12-07, on Coord-cli's questions of the same day from Kong's findings on the cli
  squash, while the owner is away. The codes are the owner's (2026-11-21 and 2026-11-23); this change only puts them in order.

## What changed in the spec
- **Section 6, the `ccjin show` row.** It is rewritten with the same codes, listed in the order they apply:
  - given a check, 6 where a named platform is still owed a proof, then 5 for a dispute with nothing answering, each
    with `--log` too;
  - then, by check or by id, 0 with a next step where `--log` finds no log on this machine;
  - 2 where no receipt for the check's code stands, or the id names none;
  - otherwise the shown receipt's verdict code.
- The row now says that, where nothing answers, `show` shows the newest standing receipt for the code, whatever its
  verdict and wherever it was made, and says why it does not answer.

## Why
The old row gave the codes in three sentences, and readers took them in different orders. Code built to one reading
was sent back by a review that held another, three times. Two points were open, and are settled here:
- A receipt named by its id under `--log` with no log here gives 0. The owner's 2026-11-21 ruling gave 0 whenever `--log`
  finds no local log. The 2026-11-23 sentence, that an id "always gives its own verdict code", was added to keep the
  owed and dispute codes away from an id, not to undo the 0.
- A dispute under `--log` with no log here gives 5, as the owed code 6 already did: the state of the check outranks
  where its log is.

No behaviour changes beyond those two points.
