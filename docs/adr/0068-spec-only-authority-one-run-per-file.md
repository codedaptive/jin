# 0068: The spec is the only authority; one run per test file

- **Date:** 2026-12-17
- **Decided by:** Jin's creator. Order #10370 (4) said to fold the rulings into the spec and then delete the rulings
  files. Answer #10384 settled ruling 91 against rules 10.4 and 10.9. Designer-Jin wrote the text. Bob may overturn
  any ruling.

## What changed

- **The rulings are in the spec.** Rulings 1 to 93 now stand in `docs/spec/SPEC-jin.md`. Coord-cli found 86 of them
  already there; the other six were added:
  - **61** (rule 10.3): at the bound, listing, Ting calls and builds are stopped with every process they started.
  - **86** (rule 10.9): the acceptance suite holds a case with a zone of 2,000 paths and a selection of 2,000 test
    files.
  - **89** (rules 3.7, 7.6 and 9.21): only the Swift runner can tell from the build which file a test is built
    from. Under the other runners, a test Ting cannot place stays a test of its whole target.
  - **91** (rules 10.4 and 10.9): see the next point.
  - **92** (rule 7.8): when Ting says files are pending, Jin asks it to catch up (`ccting sync`) and asks again for
    up to 30 seconds before it refuses.
  - **93** (rule 9.3): every call of a bounded proof counts the same set of tests in its total. A test spared on a
    later call is counted as answered, not dropped.
- **One run per test file, with or without a bound.** Rule 10.4 used to say two things under `--within`: a test with
  no stored duration runs alone, and a file run the bound would stop runs its tests one at a time. Ruling 91 replaces
  both. A file's selected tests now run in one process. Under a bound, a file is one run when its stored durations fit
  the time left, or when it has none and time remains. A test runs alone only when its file's run gave no clear result
  for it, or when the file is listed in `[feedback] per_case`. Rule 2.8's table now names `[feedback]`.
- **The 100 is argument batching.** Rule 10.9 used to give one test run at most 100 tests. Creator's answer #10384
  made the 100 a split of the arguments inside one file's run, never a cap on the tests a run holds (rule 10.1,
  ruling 47).
  - **Swift and pytest:** their file runs hand names over inside one run, in `--filter` lists of 100 for Swift and in
    a file for pytest.
  - **Cargo:** libtest takes one list only, so runners-req168 (Orc-Jin #10415) needed one more call. Ruling 86 guards
    against a command line that can fail, so the bound for cargo is the platform's limit on a command line, measured
    rather than counted. A cargo file run stays one process, passing exact module prefixes where the listing proves
    them, while its command line fits that limit. Only past it is the file split into the fewest runs that fit, and
    the output says so.
- **The rulings files go.** Once this is on develop, the orchestrator deletes `DESIGN-jin-rulings-1.md` to `-14.md`.

## Why

Two documents that can disagree give two answers to one question. Each rulings file says "where they differ, these
win". So ruling 91 beats the rule 10.4 text written before it, and ruling 47 (no batch caps) keeps ruling 86's
batching to arguments.

## What it costs

ADR 0067 named a cost that no longer holds: "a test with no stored duration runs alone under a bound". The cost now
runs the other way. The bound can stop a whole file run before its tests end. Those tests run again on the next call
(rule 10.3). When every run a call started is stopped before any test ends, `prove` says so and exits 4 (rule 10.5).
