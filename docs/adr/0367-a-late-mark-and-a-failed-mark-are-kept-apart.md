# 0367: A late mark and a failed mark are kept apart

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering Orc-Jin (#44105, the watch barrier's last part). Bob may overturn it.

## What changed

- **Rule 15.2, "The reports through a run's end":** the rows source gives two answers besides the usual one, kept
  apart. If the mark's report misses its deadline, the reports came late: the run is not kept and the call exits 5.
  If Jin could not make or remove the mark, the mark failed, with the system's error: the run is not kept and the call
  ends as `no-temp-folder`.
- **Rule 12.2:** a mark Jin cannot make or remove in its temp folder ends the call as `no-temp-folder`. The run that
  mark would have closed is not kept, and its tests are left to run.
- **The tool-fault table:** `no-temp-folder` covers a mark Jin could not make or remove.

## Why

15.2 called a late report "lost", and core now keeps two cases apart: a report that comes late, and a mark Jin could
not write. They need different outcomes. A late report may be on time at the next call, so the same command can help,
and exit 5 says that. A mark Jin cannot write means Jin cannot write its own temporary folder, and it will fail again
at every run until that folder is fixed. Repeating the command cannot help, which is what a tool fault is for, and
`no-temp-folder` already names that cure. In both cases the run cannot be judged, so it is never kept.

## What it costs

Core's two answers map to the two outcomes. No new fault name.
