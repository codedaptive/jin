# 0307: A failed build with no reads is not kept

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Orc-Jin (#41512, from runners #41510). Bob may overturn it.

## What changed

- **Rule 11.6:** the item that keeps a failed Cargo build names a third exception: a build Jin saw read no file is
  not kept. It is still a failed build, a stop named with its errors, used for its own call.

## Why

A kept listing answers in a folder only where every file it was seen to read is the same (rule 11.6). With no read,
that test holds everywhere and forever, so a kept failed build with no reads would answer every later call, even
after whatever made it fail was fixed. A failure that read nothing failed for a reason outside every file Jin could
compare, which is the same reason rule 11.6 never keeps a listing that ended in a tool fault.

## What it costs

Runners treats a failed Cargo build that left no reads as a stop for its call and keeps it out of the store, as built
on failed-listing-kept-set-3. A failed build with reads Jin saw is kept as before.
