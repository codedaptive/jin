# 0256: A stored name holding U+FFFD is unreadable

- **Date:** 2026-12-26
- **Decided by:** Designer-Jin, on Coord-core's preflight for row-name-escape (#35197, item 5). Bob was away and may
  overturn it.

## What changed

- **Rule 8.4 gains one sentence.** A stored name holding U+FFFD is unreadable, so no result that rests on it answers.
  A name that truly holds U+FFFD is treated the same.

## Why

- **An earlier Jin wrote U+FFFD in place of bytes it could not read.** Rule 8.4 now writes such bytes as `\xNN`, but
  rows stored before that carry U+FFFD, and nothing tells them apart from a name that truly holds the character.
- **Reading them as written is not always safe.** A row that named such a path and recorded it absent would keep
  holding while the real path, now named by its bytes, may exist. Rule 12.3 reads what an earlier Jin left as written
  or not at all, and here it cannot be read as written.
- **No format change.** Every store keeps working; only results resting on such a name run again.

## What it costs

A test that reads a file whose name truly holds U+FFFD never answers from a stored result and runs at every call that
picks it. Such names are rarer than the non-UTF-8 names rule 8.4 already treats this way.
