# 0029: A parallel check waits only for itself, and the locks are taken in one order

- Date: 2026-12-08
- Decided by: Designer-Jin, while the owner is away, answering Orc-Jin's request for Kong's finding pvylyy#1 on receipts.
  It writes down rulings made for receipts REQ-95, REQ-96 and REQ-87 B2 the same day, which were built.

## What changed in the spec
- **Section 11, "One run at a time in a folder".** A `parallel` check does not wait for other checks, and they do not
  wait for it; it waits only for another call of the same check. A call that changes a check's receipts (a run or a
  write-back) takes the folder's lock unless the check is parallel, then the check's own lock, always in that order.

## Why
- **Section 4 says a parallel check "may run while another check runs".** That holds whichever starts first, so a
  check that is not parallel does not wait for a parallel one either. A shared-and-exclusive folder lock was
  rejected, because under it a parallel check waits for a run that is not parallel.
- **Two runs of one check still wait for each other,** and the second is answered by the first's receipt when the key
  is the same, as section 11 already says for any second caller.
- **The write-back follows the same rule,** because "does not wait for other checks" covers the check's whole call,
  not only its run.
- **One order, folder then check,** is what keeps two callers from each waiting for the other. Kong's finding asked
  for the order in the spec. The store's own index lock, innermost, is internal and stays in the receipts crate's
  interface, which states the whole order.
