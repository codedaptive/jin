# 0276: Failed waits, a call's own deadline, and the declared outside walk

- **Date:** 2026-12-27
- **Decided by:** Designer-Jin, answering Coord-runners and Coord-core (#37986, #38001, #38008, #38054), and Coord-cli (#38010). Bob was away and may overturn it.

## What changed

- **Rule 9.19** says an `init` listing during which a file or a listed folder's names changed is not kept, and
  `init` then exits 5 and writes nothing.
- **Rule 10.5** no longer gives a failed wait as an example of a fault met after the bound: a test process's failed
  wait first seen then is the bound's (rule 15.3), so it names nothing.
- **Rule 10.3** says a git or Ting call keeps its own result only when it ended before its own deadline; an end first
  seen after the deadline is the deadline's, as for any run's own limit (rule 10.10).
- **Rule 8.2** says a tool's cache under a declared folder is part of it, and Jin's own state is never part of one.
- **Rule 8.4** measures "shortest" in the written form's bytes and adds a last tie-break between two names of one
  file: the written form that sorts first by its bytes.
- **Rule 15.2** says the shared walk gives each declared path in both its canonical and plain forms, each declared
  file once, and a special member as one unreadable file without making the folder's names unreadable.
- **Rule 15.3** says a run whose wait failed keeps every result the tool had reported, gives the rest no result
  (never an error), and that runners hand back every fault they meet in a call, not only the first.

## Why

Kong read 10.5's example against 15.3, and a runner kept only its first fault per run, dropping later ones that 9.1
must rank and name.

## What it costs

Runners carry a list of faults where one was kept; no other lane changes.
