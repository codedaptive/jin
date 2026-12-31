# 0332: Inputs not known, a told program beside an untold one, and the system's folders

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Coord-runners (#42881, rvkwkows findings 13, 21 and 27). Bob may overturn it.

## What changed

- **Rule 11.5, a dependency file Jin cannot read:** it says nothing, so the program's inputs are not known, as with no
  dependency file. The build is used and never ended by it.
- **Rule 11.5, a told and an untold new program in one run:** the first run of a newly discovered program supplies no
  pass where a second run would tell what it is built from. When the same run also started a program whose inputs
  nothing tells, its result is kept covering every tracked file and runs no second time.
- **Rule 11.5, form 1:** the folders the system protects are `/bin`, `/sbin`, `/usr` but not `/usr/local`, and
  `/System`.

## Why

An unreadable `.d` ended the build in four places, while 11.5 uses a build whose trace lost reads and makes a program
whose inputs nothing tells cover the repository. An unreadable file tells no more than an absent one.

The second run of a told program exists so its result covers what it is built from. A result that already covers
every tracked file goes stale on any change; a second run could only make that cover narrower, never make the result
safer.

The system protects `/usr` but leaves `/usr/local` writable for programs the user installs, such as Homebrew's on
Intel Macs. Those programs can be traced, so counting them as protected would hide their reads.

## What it costs

A run with an untold program keeps a result that goes stale on any change to the repository, until a later build is
seen.
