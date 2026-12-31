# 0403: An open call record ages out only by count

- **Date:** 2026-12-30
- **Decided by:** Designer-Jin, taking two review advisories on cli's `show` fix (Coord-cli #46267, request
  #46258). Applies to 2.0.x and 2.1.x, as a correction of the text to match the code (Orc #46276). Bob may
  overturn it.

## What changed

- **Rule 12.6, the failed-close paragraph.** What a call that could not close holds ages out one hour after its last
  write to the store, as an unclosed call's holds do (rule 12.5). Its record stays open. The sentence said "the
  record ages out", which named the wrong thing.
- **Rule 12.6, the record paragraph.** An open record never ages out by time. It goes only when 20 newer open records
  are kept.
- **Rule 12.6, `show`.** `show` names each call whose open record Jin keeps, `prove`, `init` and `forget` alike.
- **Section 13's feedback table.** The `show` row names a call with no recorded end of any of the three kinds, not
  only a `prove`.

## Why

Rule 12.6 kept the holds and the records apart in one paragraph: holds last until the close or one hour, records stay
as the newest 20. The failed-close sentence above it said that the record ages out after an hour. Read beside the
paragraph below, that could mean `show` should leave out an open call older than an hour, which no store does and
the newest-20 rule does not say. The one hour was always the holds' limit (rule 12.5).

The feedback row named only `prove`, while rules 9.28 and 12.6 give `show` every call with no recorded end, and
`init` and `forget` make records too. cli's fix shows all three, so the row now matches it.

## What it costs

Nothing beyond the words. cli's `show` already renders the store's open records with no age filter.
