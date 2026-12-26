# 0257: Only the written form of a name reads back

- **Date:** 2026-12-26
- **Decided by:** Orc-Jin, on row-name-escape (#35321), written into the spec by Designer-Jin (#35322). Bob was away
  and may overturn it.

## What changed

- **Rule 8.4 gains one sentence.** Only the exact form Jin writes reads back. A stored name with any other escape
  (`\x41` for a byte Jin writes as it is, `\xFF` in capitals, a lone backslash) is unreadable, as is one holding
  U+FFFD. So an escape never reads back as a separator or a dot.

## Why

- **One to one both ways.** Rule 8.4 writes every name in one form. If a second form also read back, two stored
  names could stand for one path, and rule 8.4's promise that names are never kept alike would hold only one way.
- **A name must not turn into another path.** Accepting `\x2f` or `\x2e` would let a stored row name a path through a
  separator or a `..` that was never in the name on disk.
- **Unreadable is already the safe answer.** Rule 12.3 reads what an earlier Jin left as written or not at all; a
  result resting on an unreadable name runs again (ADR 0256 does the same for U+FFFD).

## What it costs

Nothing Jin wrote is lost: every name Jin stores is in the written form. Only a row damaged or written by hand stops
answering.
