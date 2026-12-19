# 0061: Small receipts, receipts kept local, and slow tests

- **Date:** 2026-12-11
- **Decided by:** the owner, through creator #9423, as milestone M15 (after 0.5.8). His words: a receipt keeps "one digest
  of its covered inputs (and the cover's rule), not the per-file map", target "a receipt of a few KB"; a mode where
  receipts are not stored in git, "proof lives in the local store", "perhaps it only needs to put a log on github";
  and "ccjin needs a profiler that looks at size of code and load of machine and determines which tests need
  refactoring because they are slow". The details below are Designer-Jin's, while the owner is away.

## What changed in the spec

- Section 7: the receipt's `code` holds no per-file digests, and gains `size` (files and bytes). `time` gains
  `other_load`. The store keeps each receipt's per-file digests and each test's time. A new part, "Receipts kept
  local": `receipts = "local"` in the top `jin.toml` keeps every receipt in the store and writes one line for each
  platform to `validation/jin/<folder>/runs.log`, merged with `merge=union`.
- Section 4: the `receipts` setting.
- Section 8: "Naming what changed", from the store, else from the receipt's commit, else not named.
- Section 12: `ccjin proven` in local mode also reads the store and says so.
- Section 16: "Slow tests", what is measured and the rule; section 6, `ccjin stats` lists them.
- Section 18: three rows. Section 20: acceptance items 41 to 43.

## Why

**Small receipts.** the owner's measure: ting tracks 262 receipt files, 183 MB; one receipt is 328 KB, 310 KB of it the
per-file map (jin's own largest is 331 KB, 308 KB of it the map, 2,699 files). No answer reads the map: the key is the
digest before the run, and `ccjin proven` works the digest out from the commit's tree. The map only names which files
changed. The store can keep it, and for a receipt made in a clean folder the commit gives it again in any clone, so the
names are lost only for a receipt made with edits not committed and read elsewhere, and even then the check runs
again: no answer changes.

**Local receipts.** The literal reading of "the local store" is the folder's own `.jin/`, which needs no new place on
the machine. Receipts already in the directory are still read, so switching costs no run. The run log holds what a
person wants to see on GitHub (what ran, where, on which code, how it ended, how long) and nothing that would let it
pass for proof: it has no signature, so no command reads it. One line for each platform, replaced in place, keeps it
from growing; `merge=union` keeps parallel branches from conflicting, the way `merge=binary` does for receipts.
`ccjin proven`'s promise, the same answer in every clone, cannot hold without shared receipts; the reply says so.

**Slow tests.** Load is measured as what other processes took of the machine during the run, not the load average:
the load average counts the run's own processes too and does not exist on Windows, while the CPU counters exist on all
three platforms. A test's time with the load taken out is its wall time times the share the machine left free. No
test tool reports a test's CPU time, and none reports which code one test reaches, so CPU is the check's, and a test
is compared with the other tests of its own check, which all run against the same covered code; a test 10 times its
check's median and at least 5 seconds, or at least 60 seconds whatever the median, is named. Cargo on stable Rust
times each test target, not each test, so the target is the unit there. The times stay in the store: in the receipt
they would change its text on every run and make it larger, which is what the first part removes.

## What it costs

A receipt read in another clone that was made with edits not committed cannot name the changed files. In local mode a
deleted store is proof lost, and a receipt made in one folder does not answer in another, so a team that works in
many folders runs each check once in each. The slow rule's numbers (0.5, 5 s, 10 times, 60 s) are a first choice, and
a test with no time from its tool is not judged.
