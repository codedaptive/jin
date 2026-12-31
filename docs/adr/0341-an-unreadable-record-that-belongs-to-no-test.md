# 0341: An unreadable record that belongs to no test

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-store (#43071, silent reads part 4). Bob may overturn it.

## What changed

- **Rule 12.3:** a record Jin cannot read that belongs to no test is named once, by what owns it in words the reader
  knows: `<owner>: a stored record cannot be read (<reason>); <what that means>.` A kept listing's root is listed
  again, a build record's build is made again, a stored finding is not shown (and is named under its test where that
  can be read), and a record the store keeps for itself is left as it is. None is a fault or `store-not-ready`. Such
  a record is never overwritten, removed or read as a value it might have held; a save writes a new record beside it,
  at the next id above the highest readable one.
- **Rule 12.1:** a recorded first-commit id Jin cannot read is not none and is never recorded over. Under a short name
  it counts as another first commit, so the call uses the full-id names; under the full id it is named once and
  changes nothing.

## Why

12.3 names each unreadable record "with its test", but kept listings, build records, some findings and the store's
own records have no test, so five reads met damage and said nothing. The line takes `proven`'s existing form, so
every such line reads alike. Reading damage as none or empty is the silent repair 12.3 already forbids: the store
wrote an empty digest over an unreadable cell and deleted an unreadable block without a word.

An unreadable recorded id cannot show that a short-named database is this repository's, and 12.1 promises two
repositories never share a store, so the safe reading is "not ours". The full id needs no check.

## What it costs

A store whose short-named database has an unreadable id makes the full-id database beside it, and the damaged one
is no longer used.
