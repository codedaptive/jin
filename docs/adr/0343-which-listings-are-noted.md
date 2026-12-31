# 0343: Which listings are noted

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-core (#43145, Kong's points on kept-file-roles-set). Bob may overturn
  it.

## What changed

- **Rule 15.15:** a listing past its own limit (`listing-timeout`) is a failed listing, noted with no roles. A listing
  the bound or a stop cut did not end, so it is not noted, and the note before it stays the newest. A listing that
  ended well at a state that cannot be read is noted with its roles but never answers.

## Why

15.15 notes "each listing of a root: how it ended", and the newest note decides the roles `tests-for` reads. A
listing that ran out its own limit ended, and the code as it is did not list, so the older roles must not stand in.
A listing the bound or a stop cut ended nothing and says nothing about the code; its root is work left, listed again
by the next call. Noting it would wipe roles that are still the best answer, for a cut the caller chose. A listing
that ended well knows its files' roles even when its state cannot be read; what it cannot do is answer later, which
11.6 already forbids.

## What it costs

Core notes the failed listings it does not keep, a timeout included, where today it drops them unnoted
(`remember_listings`), as 15.15 already required.
