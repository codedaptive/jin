# 0365: A mark in Jin's temp folder closes a run's reports

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering core (#44036, watch-names-barrier, severity 1). Bob may overturn it.

## What changed

- **Rule 12.2:** Jin judges a run only once every report through the run's end has reached it. As the run ends, Jin
  makes and removes a file of a unique name in its own temp folder, watched through the same reports from the start
  of the call, and that file's report closes the run's reports. Jin never writes into the repository for this. A
  report that does not come in time leaves the run not kept, and its line names the late reports. Jin's mark is no
  change to any run.
- **Rule 10.13:** a new row. The closing mark's report waits 5 seconds. Past that, the run is not kept and the call
  exits 5, never `cannot-watch`.
- **Rule 15.2:** a new bullet. Asked what came and went during a run, the rows source answers only after the closing
  mark's report, and answers that the reports were lost when it misses its deadline.

## Why

The system's reports of names added and removed come late and with no end of their own. A fixed wait after the run
missed a name made and removed near the end, so a run that should not have been kept was kept. Reports on one stream
arrive in order, so the report of a file Jin makes after the run proves every earlier report is in.

Core proposed making the mark inside the repository. Jin writes nothing into the repository (rule 14.3: the `.jin/`
folder is gone for good; and Jin never edits the code it judges). A mark in the tree would also be seen by
anything else watching it, a second Jin call among them, which would take another call's mark for a change. Jin's own
temp folder, added to the same watch, gives the same order and touches nothing of the user's.

A late report is not `cannot-watch`. That fault is for a folder the system will not report on at all, where a repeat
cannot help. A late report may be on time at the next call, so the run is not kept and the same command repeats the
work.

## What it costs

A wait at each run's end, which is normally a few milliseconds. The temp folder must be watched from the start of the
call, not added at the run's end. The barrier proves order only where the system orders one watch's reports across
the folders it covers (one FSEvents stream, one inotify queue), and a test row must pin that. Where a system gives each
folder its own unordered reports, as Windows does, the barrier cannot be proven there, and that comes back to the
designer with its evidence before any Windows build of it.
