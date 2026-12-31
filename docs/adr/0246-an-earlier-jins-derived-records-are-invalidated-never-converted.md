# 0246: an earlier Jin's derived records are invalidated, never converted

- **Date:** 2026-12-24
- **Decided by:** creator (#27490), applying Bob's ruling that there is no backward compatibility requirement (ADR
  0244) to the evidence in Designer-Jin's J-OLD-DATA report (#27486). Spec text by Designer-Jin.

## What changed

- **Rule 12.3 gains a bullet:** what an earlier Jin left is read as written, or not at all.
  - Jin converts, upgrades and repairs none of it.
  - A derived record it cannot read as written is missing, and its test runs fresh. Derived records are results,
    receipts, listings, input sets and build records.
  - Jin never infers a pass from such a record.
- **The records no run can make again stand** wherever Jin can read them as written, and the rule never removes them.
  They are stored disputes, failures and errors, findings, and `forget` reasons.
- **Rule 12.3 loses the one-time repair** of an older store's damaged input sets. A result whose input set cannot be
  read as written is missing.
- **Rule 11.1 says the rules that read older data convert none of it.**

## Why

- **A missing result costs only a rerun.** It is never a pass (rules 4.20, 6.7 and 12.5), so invalidating derived
  data can never give a false green.
- **A conversion is work done only for an earlier Jin.** Bob's ruling drops that work.
- **Disputes, failures and errors, findings and reasons cannot be remade.** A flaky failure may not come back, and a
  person typed each reason. Creator #27490 keeps them.

## What it costs

- **Conversions leave active work.** Orc drops the 12.3 input-set repair, the store's 14-to-15 `version_sets` upgrade
  and the old two-field inventory read where they are not built. Under rule 12.5, a result whose versions Jin does not
  know in full already counts as made with the current ones, and an unreadable listing is made again (rule 10.6).
- **Not changed here:**
  - Rule 12.3's built dropping of receipts when an older database is opened. Receipts are derived, so nothing that
    cannot be remade is lost.
  - Rule 8.6's rewrite of an older store so that it keeps no variable value. That rewrite keeps secrets out of the
    store, which is a security reason, not a compatibility one.
