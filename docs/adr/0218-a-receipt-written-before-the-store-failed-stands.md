# 0218: a receipt written before the store failed stands

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin (#23716), on Orc-Jin's #23703 (fact 13374152). Neither of the two options (W, H) was
  taken.

## What changed

- **Rule 7.8, the bullet on a store that fails after tests launched.** The text now says in so many words that once
  the store fails, nothing more is saved and no receipt is written. Results and receipts saved before the failure stay
  saved. A receipt rests only on its results (rule 4.7), so a receipt written before a later save failed (such as one
  of the call's history saves) is true and stands, and the report names it. The call still ends as `store-not-ready`
  (exit 4), or exit 1 on a found failure, and never exits 0.

## Why

- **The question.** Cli's last saves (the full-run finding, feedback, repeated faults and the invocation row) run
  after core writes receipts. Orc and core read 7.8 to mean that a failure in those saves must leave no receipt. They
  offered two options: (W) a store method that withdraws a receipt written in this call, or (H) receipts held back
  until the last save.
- **7.8 is about time order, and the receipt is true.** Results saved before the failure stay saved, and a receipt
  rests on nothing but its results. The last saves are history, and no receipt rests on them. Taking the receipt away
  would make the next call redo work whose answer is already known and correct.
- **W fails in the very case it is for.** It must write to the store that just failed, and a failed store refuses
  writes.
- **H throws away a true receipt** over an invocation row, and moves the store's dispute refusal later in the call.

## What it costs

Nothing new is built: no withdraw method and no last-saves hook. The store's failure latch already refuses every write
after a failure.
