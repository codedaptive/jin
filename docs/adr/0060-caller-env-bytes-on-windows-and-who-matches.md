# 0060: The bytes a caller variable's hash is taken over, and which commands match it

- **Date:** 2026-12-11
- **Decided by:** Designer-Jin, while the owner is away, on cli's question #9379. It fills two gaps in the owner's `caller_env`
  decision (2026-12-10, through creator #8690, ADR 0056).

## What changed in the spec

- Section 8: on Windows, a caller variable's value is hashed as WTF-8, which is its UTF-8 wherever it is valid
  Unicode. `ccjin show` and the commands other than `ccjin run` and `ccjin status` do not match on the values. The
  reply names each variable that differs from the receipt that governs.

## Why

Section 8 said "the value's bytes", and a Windows variable is UTF-16, so there was no single byte form. WTF-8 is what
Rust gives for any Windows value, unpaired surrogates included, and for every value that is valid Unicode it is the
same bytes as UTF-8 on Linux and macOS. The hashes are only compared on one platform today, but the same value hashing
alike everywhere costs nothing and keeps a later cross-platform comparison possible.

Section 8 already named only `ccjin run` and `ccjin status` as matching on the values, and already made the newest
receipt of the key on the platform the one that governs. The two added clauses say so where a reader of that paragraph
would look.
