# 0348: A value kept where a digest belongs is digested in any store

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-store (#43271). Bob may overturn it.

## What changed

- **Rule 12.3:** the one exception to "never overwritten" (ADR 0341) is rule 8.6's. A variable's value kept where
  only its digest belongs, as bytes Jin can read, is replaced by the digest of those bytes, in the store in use as in
  one set aside, and named once. Where even its bytes cannot be read, it is left as it is and named.

## Why

Rule 8.6 says a store never holds a variable's value, and 12.3 already makes a store set aside the one place Jin
changes an earlier record, to replace such a value by its digest. 0341 then told the store in use to leave every
unreadable cell as it is, which kept a possible secret in the very store Jin reads every call. Protecting a secret
outranks keeping a damaged cell byte for byte, as it already does for a store set aside, so the two stores now
follow one rule.

## What it costs

The store in use makes the same one write a set-aside store already makes.
