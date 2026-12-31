# 0252: The store promises a test's whole stored history

- **Date:** 2026-12-25
- **Decided by:** Designer-Jin. Kong raised wkqprzls#10 (sev 2, boundary) on the store change published in
  49815fb4, and Orc-Jin asked for the spec text (#33268); the answer was #33272. Bob was away and may overturn it.

## What changed

- **Section 15 gains rule 15.6, the stored history from the store to the procedure and the program.** Asked for a
  test's stored results, every store gives, per code, every record not forgotten, oldest first. Each record carries
  the time it was stored and the build of Jin its versions name, or none.
- **A history with a record the store cannot read is missing as a whole.** The store names each such record and says
  what is wrong with it in plain words, beside the records it could read.
- **The split of the judging.** The store decides what cannot be read: a field, the versions, the inputs or the code.
  It also places a record whose code cannot be read in the history of every code whose newest record is not newer.
  The caller decides what answers, including whether this Jin can give the build a record names.
- **No rule above section 15 changes.** Rules 4.20, 12.3 and 12.5 already said what Jin does with such records.

## Why

- **The shape crossed a zone boundary with no promise behind it.** Store schema 19 made each record carry its time
  and Jin build, and made the answer either a readable history or a missing one. The procedure and the program now
  read those fields to apply rules 12.3 and 12.5. Section 15 holds what one zone may rely on from another (ADR 0064,
  ADR 0230), and nothing said what the store owed them.
- **One judge for each question.** Rule 12.3's ordering rules (an equal time is not newer, an unreadable time counts
  as newest) give one answer only if one side applies them. Letting the store decide what cannot be read, and the
  caller decide what answers, keeps every verb that reads a history agreeing (rule 1 of the house design rule).
- **Stand-ins must not drift.** The procedure's and cli's tests read histories from stand-in stores. The promise is
  what the store's contract suite holds every store to, the stand-ins included (rule 6 of the house design rule).

## What it costs

Nothing new in code: the database store already answers this way through the shared history function in the store
interface crate. A stand-in that answers otherwise fails the store's contract suite, and that suite is where this
promise is proven.
