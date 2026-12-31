# 0279: The key form's last part

- **Date:** 2026-12-27
- **Decided by:** Designer-Jin, answering Coord-runners (#38311, #38326). Bob was away and may overturn it.

## What changed

- **Rule 15.8** says a final `.` or `..`, or a trailing separator, is not the key form's last part: the path is
  resolved through it, and only a real name as the last part is kept as given.

## Why

Kong read "the last part" in ADR 0278's key form as taking in `link/.`, which would key a folder reached through a
link by the link's name; plain-path's key form is built to resolve it.

## What it costs

Nothing beyond plain-path's key form, already built to this text.
