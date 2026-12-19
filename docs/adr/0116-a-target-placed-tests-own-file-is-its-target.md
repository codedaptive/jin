# 0116: A target-placed test's own file is its target

- **Date:** 2026-12-18
- **Decided by:** Designer-Jin, on core's question (#11801), sent on by Orc-Jin (#11815). This widens Orc-Jin's pick,
  the target's source file alone.

## What changed

Rule 7.5 gains a paragraph. A test Jin could not place belongs to its test target as a whole. Where a rule speaks of
a test's own file (rules 4.10 and 6.4), such a test's own file is every file its target is built from. A file it was
seen to read that its target is not built from, such as a fixture, stays a recorded read.

## Why

- **Its file is its target already.** Rules 6.8 and 7.5 say so, and a change to any file the target is built from
  selects it. That is what rule 6.4 gives as the reason to leave a test's own file out of its recorded reads: its
  result covers the file, and a change to it selects the test.
- **The source file alone leaves the gap open.** With only the target's root source file left out, a row for another
  file of the target would still count as a recorded read. A pass on an uncertain reach could then be spared on no
  evidence, which is the case ADR 0107 closed.
- **A fixture is real evidence.** A file the test opened that its build did not compile shows what it reads at run
  time, so it keeps counting.

## What it costs

A target-placed test whose only reads are its target's own files has no recorded reads. It runs again when Ting
reaches it only uncertainly.
