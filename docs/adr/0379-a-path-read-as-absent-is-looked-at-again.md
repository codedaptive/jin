# 0379: A path read as absent is looked at again, and no folder is dated for it

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering core (#45584, from the review and Kong's check of core 34f60b1f). It is a
  2.0 correctness fix and replaces the folder climb ADR 0378 added. Bob may overturn it.

## What changed

- **Rule 12.2, a path read as absent.** The end look looks at the path itself again. The path still holds when,
  at the end, it is absent as rule 4.25 says, for whatever reason, or it is one the run made. Otherwise it has
  changed, as it has when Jin cannot look at it. Two reasons count as absent: its folder is gone, or a file stands
  where a folder above it was. Jin dates no folder for a path read as absent, so the nearest-folder climb ADR 0378
  added is gone.
- **Rule 12.2, a folder the run listed.** The text now says plainly that the trace gives only the run's own
  evidence. A move is explained when the folder's names at the end are the names the run listed. Both sides leave
  out the names the run made or removed and those the walk passes over. The old first condition was "every name
  the trace shows is the run's own or passed over". That always held, since the trace shows only the run's own
  names, so it is dropped.
- **Rule 15.2, the end look bullet.** It asks whether a path read as absent still holds, and drops the nearest
  folder.

## Why

Core built ADR 0378 and its review found the rule could not be checked as written. RunEvidence holds only the run's
own names, so "each name the trace shows is the run's own" can never fail. Core then reached for "the run made some
name there", which the SPEC never said.

Under ADR 0370 a folder the run only probed for absent paths was explained exactly when each such path was still
absent, or made by the run, at the end. The folder's date added nothing. Whatever moved it beside those paths changes
nothing the run read. Looking at the path itself is the same check, made directly. It also answers the questions the
climb raised:
- a missing holder;
- a holder that is a file;
- a folder replaced by a file.

All three come under rule 4.25's one meaning of absent.

## What it costs

- A path another process made and removed again during the run goes unseen with the watch off. ADR 0369 already
  accepts that for a listed folder. With `watch = true`, its report still counts.
- Nothing else. It is one look per absent read, as before, and no climb.
