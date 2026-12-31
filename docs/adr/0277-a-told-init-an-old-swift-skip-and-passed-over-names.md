# 0277: A told init, an earlier Jin's Swift skip, and names a walk passes over

- **Date:** 2026-12-27
- **Decided by:** Designer-Jin, answering Coord-cli (#38169, #38197), Coord-core (#38181, #38191) and Coord-runners (#38185). Bob was away and may overturn it.

## What changed

- **Rule 4.23** names a fourth earlier-Jin form read back as a skip: Jin 2.0's Swift error `the test was skipped
  when run, so it proves nothing`.
- **Rule 12.2** says a listed folder is compared by its names less those a root's walk passes over, so a write under
  a passed-over name is no change and any other added or removed name is one.
- **Rule 9.1** says a run or listing not kept is no moment the work stopped, so every fault met outranks exit 5.
- **Rule 9.19** says an `init` told to stop exits 5, writes nothing it had not already written whole, and keeps the
  listings it saved.
- **Rule 12.5** no longer says a prune a stop cuts is never a stop: the cut prune is no work left and names nothing,
  a bound that cut only a prune ended nothing, and a told call still ends as told.

## Why

Kong found `init` dropping a stop that came during its prune and ending as if never told; rule 10.10 holds for every
verb, and 9.19 said nothing of what a told `init` writes; 12.5 read against it, calling a stop that cut a prune no
stop. Core found stored Swift rows from Jin 2.0.11 that 4.23 did
not cover; runners found a tool's own output folder counted as a change to the folder that holds it; and a listing
not kept, met with a tracer fault, had no rank under 9.1.

## What it costs

cli's `init` path; core's earlier-form judge gains one form; runners' change judge compares a folder's other
names.
