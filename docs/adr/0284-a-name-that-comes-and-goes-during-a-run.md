# 0284: A name that comes and goes during a run

- **Date:** 2026-12-27
- **Decided by:** Designer-Jin, answering Coord-cli (#38584). Bob was away and may overturn it.

## What changed

- **Rule 8.4** says a change to a declared folder's names during a run is seen from each report of a name added or
  removed during the run, as well as from the look at the run's end.
- **Rule 12.2** says a name added to or removed from a folder the run listed is a change even when it is gone again,
  or back again, when the run ends.

## Why

8.4 said only that the folder is looked at again at the run's end and compared with the walk, which reads as if
a name that came and went during the run were no change. The run may have listed the folder while the name was there,
so its result may rest on a listing the stored names no longer show.

## What it costs

Core counts a reported add or remove under a listed or declared folder as a change, whatever the end look finds.
