# 0405: The link look is for watching calls and outside the check

- **Date:** 2026-12-30
- **Decided by:** Designer-Jin, answering Kong's two questions on ADR 0404 (Orc #46509, answered #46511). Applies to
  2.1.x. Bob may overturn it.

## What changed

- **Rule 12.2, which calls.** The look for the folders links lead to from each root the call will list, and the
  rule that a link made after the start is a change to a listing, hold only when the call watches. By default no
  such look is made, and rule 11.8 excuses a listing's own work as it always has.
- **Rule 12.2, its bound.** That look is no part of the check of stored results and is not cut by its deadline. It
  is no wait (rule 15.10), so it has no deadline of its own; `--within` bounds it as it bounds the call. It may use
  what the check's walk of the same root found.
- **Rule 10.13's table, the check row.** The readings kept out of the check are now three: that look joins the
  declared `outside` files read as they are now and the look for gone files.
- **Rule 15.2, a bound.** The rows source's check deadline never cuts that look either.
- **Rule 12.2, line width.** The paragraph ADR 0404 touched is wrapped to the section's width.

## Why

ADR 0404's sentence named "a folder whose reports Jin is not taking". With no watch Jin takes no reports, so read
alone it made every link a listing's build makes a change, which nobody meant. The paragraph already said its report
rules hold only with a watch; the sentence now says so itself.

The look decides which folders are watched. If the check's 60 seconds cut it, a folder behind a link would go
unwatched, which is the hole ADR 0404 closed. So it stands beside the two other readings that are never cut by the
check, for the same reason: what they find decides the call, not only what can be answered from the store.

## What it costs

Nothing new: ADR 0404's look, now bounded only by `--within`.
