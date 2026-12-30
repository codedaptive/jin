# 0400: A listing settles with its note and its own end time

- **Date:** 2026-12-30
- **Decided by:** Designer-Jin, answering core (#46165, the 2c preflight for staged listings). Applies to 2.1.x. Bob
  may overturn it.

## What changed

- **Rule 12.2, "What settling is".**
  - A listing's note (rule 15.15) settles with its listing. When that listing is not kept, its note goes with it,
    and the note before it stays the newest.
  - The time a settled listing keeps is the moment its attempt returned. That holds whether it ended well or as a
    kept failure.
- **Rule 12.2, "Which calls watch".** Whether a call runs tests is fixed by what was asked, at the call's start. It
  never depends on what the call then launches. `prove --plan` runs none. A `prove` that lists a root and then finds
  no test to launch still watches, and it settles its listings.
- **Rule 12.2, "The settle window", and the 10.13 settle row.** The window counts from the end of the call's last run
  or listing. A call that made neither has nothing to settle and waits for nothing.
- **Rule 15.15.** It points to the settling rule for notes.

## Why

Core picked a choice for each of four gaps. I took three of them as they were and turned down one.

- **The note (core's pick was save as made; turned down).** The test that ADR 0396 set is whether a later call
  answers from the record, not whether the record is stored as a finding. A later call does answer from a note:
  `tests-for` reads the newest note's roles as stored, and the newest note decides even when it holds no roles. If a
  note were saved as made, a listing withdrawn by a report would still leave its note as the newest. Its roles would
  come from files read while they changed, and that is the wrong answer settling exists to prevent. The note before
  it staying the newest is what 15.15 already does for a listing the bound or a stop cut.
- **The time (core's pick, taken).** "Each keeps the time its run ended" left a listing's time unnamed. The moment
  its attempt returned is the one time that both a listing that ended well and a kept failure have.
- **Which calls watch (core's pick, taken).** A call can't know at its start whether it will launch anything, so a
  rule based on what it launches would decide too late to start taking reports. A listing is judged by those reports
  just as a run is. The SPEC already names `--plan` and `proven` as calls that run no test, which is a matter of what was asked.
- **The window with no run.** "After the call's last run" gave no deadline to a call that only listed, although that
  call has listings to settle.

Core's second gap needed no change. Rule 10.5 counts what a call saves, and rule 12.2 says that settling is the one
save. So a staged listing counts toward the stop and bound lines only once it has settled.

## What it costs

Core stages listing notes with their listings, instead of saving them as made. It also starts the settle deadline
from the last run or listing. Core writes notes through the store's findings. Core and store will find, in their own
code, whether the settlement needs to carry them as a kind of its own.
