# 0145: A failed store is unusable wherever it is met

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Orc-Jin's #12713 (Coord-store #12687). It takes Orc's pick.

## What changed

- **Rule 12.3** gains a bullet. A failure of the store itself makes the store unusable for the rest of the call,
  wherever Jin meets it. That covers a failed query, a lock, or a failed read or write of its files. It holds while
  reading a test's older entries, too.
  - A damaged record is not such a failure. That record alone is missing, and the store stays usable.

## Why

- **12.3 had two kinds of trouble but named only some causes of the second.**
  - A record Jin cannot read is passed over.
  - A store Jin cannot use stops being read and written for the call. Its causes were named as a database it cannot
    open, a newer database, and a deadline.
  - A query or a read of the store's files that fails partway through a call is the store failing. It is not one
    record failing, so the second kind applies.
- **Store already behaves this way.** A failed query, lock or I/O marks the handle; a damaged output record comes back
  untagged and leaves the handle usable (store `481f3f9f`). This bullet makes that the rule.
- **The newest entry decides a test's result, not the store's health.** Take a test whose newest entry Jin cannot read
  and whose older entry hit a failed query.
  - The test is missing either way.
  - The failure also tells Jin that this call must save nothing and say so once (`store-unusable`).
  - Reporting only Missing would hide a failing store, and the call would go on writing to it.

## What it costs

- A store that fails once in a call is unused for the rest of that call. The next call tries it again.
