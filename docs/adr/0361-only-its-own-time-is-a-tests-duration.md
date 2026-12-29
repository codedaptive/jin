# 0361: Only its own time is a test's duration

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering Orc-Jin (#43877, from runners after ADR 0358). Bob may overturn it.

## What changed

- **Rule 10.6:** a test's stored and shown duration is the time measured for that test alone, under every runner,
  and rules 13.6 and 13.7 judge only that. Time no test owns, such as a process's start and collection under pytest
  or Swift, or the whole of a run with no test's own time, is the file's. It is kept once with the file's run and
  never divided among its tests.
- **Rule 10.4:** the time a file's last run kept for the file itself is added once to the sum of its selected tests'
  stored durations when Jin judges whether the file fits.

## Why

ADR 0358 stopped Cargo writing a share of one process's time as each test's duration. Pytest's split
(`cjin-runner-pytest/src/results/split.rs:34-37`) does the same with what is left over: it adds an equal share of the
process's overhead to each test's own measured time. Its limit check already uses the own time, but the stored
duration carries the share, so rule 13.7's comparison with peers is made on numbers that are not the tests' own.
A uniform share lifts the fast tests most and can hide an outlier. The same holds wherever Swift splits a run. The
overhead is a real cost of running the file, so rule 10.4 must still count it, once.

## What it costs

A follow-on order to runners for pytest and Swift: store own times per test and the overhead once with the file.
Stored durations shrink by their old share. Bound fitting changes only by counting the overhead once instead of
spreading it over the tests.
