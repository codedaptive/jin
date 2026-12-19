# 0169: The check deadline says what it counted

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Orc-Jin's #12993 (decision check-deadline, core #12984, omega fix 4bf46e7a and
  cb7de669).

## What changed

Rule 10.13's check-deadline row:

- **The count.** The output says how many stored results the call had to check. It no longer says how many the store
  holds.
- **The time.** The output gives the seconds of checking the deadline counted, not the time since the call began.
  The fault log's `minutes_lost` keeps counting from the start of the call (13.5).
- **What is left unchecked stays missing for the rest of the call.** Nothing checks it later in the call; the next
  call checks it afresh. A listing not checked is made afresh.
- **The listing walk counts against the budget.** A listing's walk of the folders under its root (11.6) is part of the
  check, inside the 60 seconds.

## Why

- **The count (core's a).** The code counts the stored rows the call asked about, and that is the useful number: "40,000
  of 90,000 checked" tells a reader how far the check got. The size of the whole store says nothing about this call,
  and would need a new count in the store. So the field is renamed to what it counts, and the store gains nothing.
- **The time (core's b).** The deadline counts checking time. A line that pairs "reached its deadline" with any
  other time reads as a contradiction. The time since the call began is already in the fault log.
- **Unchecked rows stay missing (core's c).** Selection is decided once, before the first launch (as 7.8 decides
  wide or picked). A row checked later in the call could answer for a test already set to run fresh, so one call
  would hold two answers for it. Checking it later would also only move the time the deadline saved, not save it.
- **The listing walk (core's d).** The row already named listings among what is checked before the first launch, and
  the folder walk is how a listing is checked (11.6). An unbounded walk on a large folder is the very cost the deadline
  exists to bound, as on omega.

## What it costs

- Rows left unchecked run fresh, or list afresh, in that call. That is the price the row already named; the next call
  checks them.
