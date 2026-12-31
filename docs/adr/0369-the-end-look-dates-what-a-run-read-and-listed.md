# 0369: The end look dates what a run read and listed

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering core (#44656 and #44691, the watch barrier's macOS evidence). Bob may
  overturn it.

## What changed

- **Rule 12.2:** the system's reports are never the only proof. At the end of every run, on every system, Jin also
  dates, by change time and with the existing margin:
  - each file the run read;
  - each folder the run listed;
  - the folder that holds each path the run read as absent.

  A file whose change time moved has changed. A folder whose change time moved has had a name added or removed, and
  so has changed, unless the run's trace explains it: every name added or removed there was the run's own (rule 11.8)
  or one the walk passes over, and the names at the end, less those, are the names the run listed. An untraced run
  cannot explain a move. A reported name still counts where it came.

## Why

ADR 0365 assumed that one watch delivers its reports in order, so a mark that arrives in time proves every earlier
report arrived. Core's probe on macOS (APFS, notify 6.1.1, 40 trials, two files made and removed before the mark)
broke that. 32 of 80 names were never reported. 10 trials had a timely mark with both names missing. No loss flag
(MustScanSubDirs, UserDropped, KernelDropped) was set in any trial. One trial's only event was the mark itself. The
names were lost at the system's boundary, with no sign, so no reading of the reports can recover them.

In every one of the 32 cases, the folder's own change time moved across the file's making and removal. A change time
is one no tool sets back, and rule 12.2 already dates writes by it. Dating what the run read and listed at its end
catches what the reports dropped, and needs no report at all.

## What it costs

- One look per file read, folder listed and absent read's folder at each run's end. That is work in proportion to
  what the run read, which rule 10.9 allows.
- More runs not kept where the run's own work, or a name the walk passes over, moved a folder and the trace cannot
  show it, such as an untraced run that makes a file in a folder it listed. Such a run is repeated. That cost is
  safe: a run kept wrongly is the one error rule 12.2 exists to prevent.
- The evidence is one file system. Where change times are coarse or unreliable, the margin and the existing rule for
  a file with no change time still apply. Windows keeps its own end look by modified time and bytes.
- The watch and the mark stay as built. They still catch a name another process added and removed where the run's
  own work explains the folder's move.
