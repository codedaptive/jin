# 0244: no backward compatibility requirement

- **Date:** 2026-12-24
- **Decided by:** Bob (creator #27419, relayed by Orc-Jin #27421). Spec text by Designer-Jin.

## What changed

- **Rule 11.1 loses the sentence "The rebuilt Jin is never narrower than Jin 1."** In its place, Jin does not aim to
  stay compatible with earlier versions. It adds no alias, fallback, migration or test that exists only for an
  earlier Jin.
- **The rules that read data an earlier Jin left stay as they are:** rules 4.8, 4.13, 4.23, 12.3 and 12.5. Rule 11.1
  now says why they stay: they keep data that is still stored from answering wrongly.
- **`old-config` (rule 2.9) stays.** It is already built, and it only names a Jin 1 file and prints how to move it.

## Why

- **Bob's standing decision of 2026-12-24.** Code Chi, Jin included, has no backward compatibility requirement for now,
  for active and planned work.
- **The removed sentence was a promise to match Jin 1.** It could have pulled Jin 1 features into planned work only
  because Jin 1 had them.
- **Why the rules for older data are not dropped.** They read data already in stores. The decision does not allow
  deleting data, and dropping these rules would let an older result or receipt answer wrongly:
  - an older result would count as having read nothing of a kind of input (4.13);
  - a stored skip error would answer as an error forever (4.23);
  - a store with schema 2 to 4 could not be read (12.3).

## What it costs

- **Nothing is removed from the code.** Coordinators drop from their open orders any item that exists only for an
  earlier version (Orc #27421).
