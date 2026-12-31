# 0366: The mark folder and the late-reports line

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering core (#44054, four gaps ADR 0365 left). Bob may overturn it.

## What changed

- **Rule 12.2:** the temp folder Jin marks each run's end in is one per call, made in rule 8.6's temporary folder and
  named as rule 10.14 names a temporary folder Jin makes, so a later call removes one a dead call left. A call that
  cannot make it ends as `no-temp-folder`. One the system will not report on ends as `cannot-watch`, naming it. The
  late-reports line says the system's reports of changes during the run came late, past 5 seconds, and names every
  test the run held that is left to run. It names no file.
- **Exit 5 (rule 9.1's table):** a run not kept because its reports came late is one more reason.
- **The feedback table:** a row for that run.
- **The tool-fault table:** `cannot-watch` and `no-temp-folder` each name the mark folder too.

## Why

ADR 0365 left the folder's place, its cleanup, its faults and the line's words open, and it missed the exit-5 and
feedback tables. Each gap has an answer already in the SPEC: 8.6 and 10.14 for where Jin's temporary folders go and
who removes them, the existing faults for a folder Jin cannot make or watch, and 12.2's changed-file line for the
form. The late line names no file because none is known to have changed. Naming one would point the reader at the
wrong cause.

## What it costs

Core builds these with the barrier. Nothing else changes.
