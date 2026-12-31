# 0067: Receipts in a tree, levels declared in the test, selection through Ting

- **Date:** 2026-12-15
- **Decided by:** Bob, in the design page of 2026-12-15 (`DESIGN-jin-2026-12-15.md`). The rulings made on
  2026-12-15 and 2026-12-16 (`DESIGN-jin-rulings-1.md` to `-13.md`) settle its details; Bob made rulings 19 (as
  replaced) and 47, and the rest stand unless he overturns them.

## What changed

Jin was rebuilt on one model, now written in `docs/spec/SPEC-jin.md`:

- **A tree of receipts.** The repository is a tree: the repository node, its zones, and each zone's units. A receipt
  says that the tests of one node, at one level, passed on this code. It holds the hash of that code and the receipts
  below it that it relied on. One procedure runs at every level: trust a receipt that matches, otherwise go down one
  level, stop at a failing child, and run only the node's own tests the change reaches.
- **Receipts in Jin's database.** Receipts live in Jin's database, never in the tree. There is no receipt file to
  commit, merge or sign, and no `.jin/` folder.
- **Levels declared in the test.** Each test file carries `codechi:test <level>` on its first lines, before any
  code. Ting reads it. `jin.toml` lists the level words in order and names the zones; it no longer gives a level to a
  folder. An undeclared test file is never run. Adding the line is not a change to the test, so committing
  declarations selects nothing.
- **`init` drafts the map.** `cjin init` creates `jin.toml` with the runner tables it detects (Cargo, Python, Swift),
  and one zone per build unit, and never changes a map or runner tables that exist. A refused `init` writes nothing. It
  asks Ting in batches, never once per test file, so it finishes in minutes on thousands of test files. When every
  file of a folder goes to the same zone, it writes the folder, not its files. It advises a merge only for two zones
  that use each other in both directions, with the size of the zone it would make. For use in one direction it names
  the tests and gives two fixes: a higher level, or a stand-in. Its example of a split never separates code from the
  tests placed with it. `init --undeclared` lists only files in which a runner lists tests, each with the line it
  needs.
- **Selection through Ting.** Jin asks Ting what a change reaches, which files are tests and at what level, and
  whether code reaches another zone through its interface. What a test was seen to read adds to that answer and never
  replaces it. Jin parses no source code and builds no graph of its own. A test Ting cannot place belongs to its test
  target as a whole and does not stop the listing, or to the one file the build says it is built from. Where no such
  file is known, `init --undeclared` says the test is left out until Ting's index places it and names the Ting
  command that shows the gap. Tests that cannot be listed at all are refused as unknown, never reported as absent.
- **Stale only by an edit.** A receipt goes stale only when the code it covers, or the test, is edited. A new
  compiler, tool, package or environment changes nothing. A file outside the repository counts only when `jin.toml`
  declares it under `outside`.
- **No first recording.** A missing receipt is a stale one. Receipts appear where work happens and spread upward. A
  test with no result that the change does not reach is left alone. A full run happens only when a person asks with
  `--full --because`.
- **The caller bounds a run.** The batch caps are gone. `prove` runs every selected test to the end unless the caller
  gives `--within`. A call under `--within` either makes progress or says truthfully why not: the first launch of a
  call is made even when its stored durations exceed the time left, a later file whose durations do is held back,
  and tests that finished are saved before the call ends. A test's run is limited by its own limit or the time the
  bound leaves, whichever is less; a test the bound stops runs again on the next call, and one that cannot finish
  inside its own limit is stored as its error. A stopped test leaves nothing running: every process it started is
  ended before Jin exits. `--jobs` sets how many test files run at once.
- **No size of repository breaks Jin.** Every list handed to the database or to another program is sent in bounded
  batches or as a table, so no query, command line or message grows with the repository in a way that can fail.

## Why

Agents wrote tests with no value and reran tests they did not trust. Jin 1 kept receipts as files in the tree; they
conflicted in merges and had to be rebuilt by hand, and its hand-written covers had to be kept in step with the
code by hand. Jin 2.0 refused to work until a recording run had seen every test, and treated a new tool or
environment as a reason to run everything again. Both did more work than the change asked for.

A tree of receipts lets a level trust the level below it and look no deeper. A level declared in the test file
travels with the test and needs no folder setting. Ting already knows what code reaches what, so Jin asks it instead
of keeping its own graph. Untouched code is not being worked on, so a tool change is not a reason to run its tests;
the tools' own tests answer for them.

## What it costs

- A test file must carry a declaration before Jin runs it. `cjin init --undeclared` lists the lines to add.
- A zone test that uses another zone is reported each time it runs, until it is declared at a level above the
  zones or tested through a stand-in.
- A test above the zones covers the whole code of every zone it reaches, until Ting can say whether the reach goes
  through the zone's interface. Until then any edit in such a zone reruns it, and a repository that declares many
  tests at that level reruns many of them for one edit.
- Under `--within`, a call can end later than its bound by the time it takes to end what is running. A test with no
  stored duration runs alone under a bound, so a first bounded call can start more runs than an unbounded one.
- Jin depends on Ting 1.0.1 or later and refuses when Ting cannot answer.
- A test with no stored result that no change reaches is not run until a change reaches it or a person asks for a
  full run.

## What it supersedes

Each record below is superseded in full, unless a part is named.

- **Receipt files in the tree:** 0020, 0022, 0023, 0034, 0035, and 0061 (its receipt shapes, local mode and run
  log).
- **Covers and check files:** 0005, 0006, 0021, 0063.
- **A result keyed by tools, platform or environment:** 0007, 0056, 0059, 0060.
- **A run that records before Jin will work:** 0009.
- **A whole run when Ting cannot answer, and one build for many checks:** 0065. Jin now refuses instead, and builds
  only the packages of the selected tests.
- **A flaky verdict and its rerun:** 0001, 0008. Jin keeps Jin 2.0's disputes and `forget`, and never reruns a test
  whose stored result holds.
- **`ccjin stats`:** 0010.
- **The `.jin/` folder:** 0013, and 0066 in the part that names `.jin/logs/`.

Two records carry into the new design in substance: 0012 (code hashed as git stores it) and 0025 (a file left out of
a sparse checkout is read from the index).
