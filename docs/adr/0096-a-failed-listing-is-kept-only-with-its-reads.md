# 0096: A failed listing is kept only with the reads Jin saw it make

- **Date:** 2026-12-18
- **Decided by:** Designer-Jin, on Coord-cli's question (#11437) from cli's kept-listings lead. Under house rule 3
  (Bob, 18 December 2026; `~/dev_docs/code-chi.ai/work/METHOD-no-false-stops-2026-12-18.md`).

## What changed

Rule 11.6 gains a bullet. A failed listing whose reads Jin did not see, or that ended in a tool fault (a tool that is
not installed, a listing past its deadline), is used for its own call and never kept. A failed listing whose reads
Jin saw is kept, and answers as before: only where every file it was seen to read is the same.

## Why

- **A kept listing answers only where every file it read is the same (rule 11.6).** With no reads seen, that test
  passes everywhere, so such a failure would answer for every later call.
- **Two keys were offered, and both keep a stale failure.** Core's working copy keyed it on the whole tree, and cli's
  lead proposed the root's files. A missing `python3` lies in neither: once it is installed, the kept failure would
  still answer until some unrelated file changed. That is the poisoned stored listing on Bob's list (creator #11336).
- **A tool fault says nothing about the code (house rule 3, point 1).** A store keyed on code cannot hold it.

## What it costs

A root whose listing keeps failing this way is listed again on every call. A missing tool fails at once, and a call
that repeats a failing build without a change to the code repeats its cost.
