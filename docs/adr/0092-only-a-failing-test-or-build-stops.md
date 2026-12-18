# 0092: Only a failing test or build stops; everything else is a tool fault

- **Date:** 2026-12-18
- **Decided by:** Bob, as house rule 3 (Jin's creator, #11184 and #11336;
  `~/dev_docs/code-chi.ai/work/METHOD-no-false-stops-2026-12-18.md`). Designer-Jin wrote the rules; the calls marked
  "designer's call" below are the designer's and wait for Bob's review.

## What changed

- **Exits (9, 9.1, 13.1).** Exit 1 is the only stop: a test failed, ended in error or is disputed, a build failed, or
  `proven` finds a node not holding. Exit 4 is a tool fault: the last line is `tool fault: <reason>; slower path:
  <what to do instead>`, and `--json` gives `fault.reason` and `fault.slower_path`. Exit 3 is retired and never given.
  A stop outranks a tool fault, and both outrank exit 5.
- **Every refusal became one of three things (14.6).**
  - It warns and goes on: a `jin.toml` with no `levels` is read with `zut`, `zit` and `rit` (2.6).
  - It is a stop: a root whose build fails (11.6).
  - It is a tool fault with a reason word and a slower path: `old-config` (2.9), `tool-missing` and `listing-timeout`
    (11.6), `no-runner` (11.9, where the rest of the call now runs), `ting-not-ready` and `no-ting` at `init` (7.7),
    `listing-incomplete` (9.13), `ceiling` (9.18), `file-exists`, `unknown-level` and `no-zone` (9.23),
    `not-forgettable` (9.27), `no-progress` (10.5), `build-timeout` and `git` (10.13), `usage` and `internal`.
- **Deadlines (10.13, new).** One table names every wait, its deadline and what happens past it: a test 30 s; a build
  or a listing 6 minutes or the new optional `[limits] build` key (2.8, 10.6); Ting 10 s and 60 s, then a wide run;
  output after exit 2 s; a git call 60 s; store reads 60 s altogether in a call (12.3); one store write 60 s; the
  whole call only by `--within`.
- **Pid-checked marks (10.14, new).** A mark of work in progress names its process id and start time. A mark whose
  process is gone is cleared, with what it left half made, and never waited on.
- **The store (12.3).** A store write past its deadline makes the store unusable for the rest of the call, as a slow
  read already does.
- **Two lines brought in line with rules already made** (core's level-line work, Orc-Jin #11415): 9.26 now says a
  test of an undeclared test file is of the levels rule 3.5 gives it, not of every level; and the feedback row for
  4.6 names its three causes of a partial receipt.

## Why

- **Only a failing test or build stops work (house rule 3, point 1).** The rule leaves two exit meanings, a real stop
  and a tool fault with a reason word, and a caller never treats a tool fault as a stop. A refusal stopped work over
  something that says nothing about the code.
- **Every refusal has a slower path (point 2).** Each tool fault names one, written out, so the caller can act on the
  last line alone.
- **Every wait has a deadline (point 3).** "Each team sets its own deadlines (Bob); long builds set longer ones" is
  the `[limits] build` key. Rules 10.1 and 10.2 stand (Bob's r47 and r49): the whole call is bounded only by
  `--within`, while each part has its own deadline.
- **State left by a dead process doesn't count (point 4).** That is 10.14.

## Designer's calls (for Bob's review)

- **The `[limits] build` key,** its name and its 6-minute default (the old 10.6 limit).
- **The reason words,** and `usage` and `internal` as tool faults. The slower path of `internal` is the tests run by
  their own tool, without Jin, not the same command again: house rule 3 rejects retry loops, and a fault in Jin
  itself comes back on a retry.
- **60 seconds for a git call and for one store write.** A store write past it is the unusable store of 12.3, not a
  new reason word, so a run whose tests all held never exits 4 for a slow store.
- **`--json` field names** `fault.reason` and `fault.slower_path`.
- **A process's start time beside its id** in a mark, so a reused id never keeps a stale mark alive.
- **`init` keeps exit 4 for Ting** (as in ADR 0084): `init` is no proof and has nothing wider to fall back on; its
  slower path is a `jin.toml` written by hand.

## What it costs

- A caller that read exit 3 must now read exit 4 and its reason word.
- A build longer than 6 minutes needs its team to set `[limits] build`.
