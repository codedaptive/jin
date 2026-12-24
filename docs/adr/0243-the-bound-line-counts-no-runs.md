# 0243: the bound line counts no runs

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin, answering Coord-core #26141 (#26143) during the order await-ready-left-out r6.

## What changed

- **Rule 10.5's bound line names two kinds of work left, not three:**
  - The tests left, first by name and then as a count. They include the tests of every run the bound kept from
    starting.
  - The roots not listed.
- **The kind "runs not started" goes.** When no test run started, the line still says `0 test runs started`.
- **Rule 7.7, wording only:** an answer Ting gives for another folder is no index of this folder. Such a folder may be
  the nearest one above this folder that Ting has indexed, which Ting chooses on purpose (creator #26104). And Ting
  building the index of this same folder is not yet.

## Why

- **A run is not a test.** A run is one file's test process (rule 10.4), so it holds many tests. Counting runs not
  started as tests left would print a false count.
- **The count added nothing.** The tests left already name every test those runs hold. A count of runs in another
  unit changes nothing the reader does, because the next step is the same command either way.
- **Nothing held the count.** Building it would have meant new counting in core for no use.
- **The truthful line stays.** `0 test runs started` still keeps the line from saying nothing was launched when
  something was (rule 10.5).

## What it costs

- **Core prints one kind fewer.** No code counts runs not started today, so nothing is removed.
