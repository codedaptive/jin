# 0072: A protected program a test starts

- **Date:** 2026-12-17
- **Decided by:** Designer-Jin. Orc-Jin asked (#10487) after Kong's check of cli request 186 (Coord-cli #10485).
  ccvcslib's tests met the case (#10427).
- **Amended:** the same day, for results already stored. Orc-Jin read rule 11.5 as covering them (#10636), and
  Coord-core asked how to tell them apart (#10648).

## What changed

Rule 11.5 now covers a program a test starts that the system protects from tracing, as well as a test tool that
cannot be traced. On macOS such a program is a system program such as `/usr/bin/ssh-keygen`, `/usr/bin/pgrep` or
`/usr/bin/log`. Tracing it would mean taking away its signature's protection.

- The test runs as usual and its result is stored. Only that program's reads go unobserved.
- The test is never held back for it, and never left without a result. Until now the run gave such a test no result
  (`crates/cjin-execution/src/check.rs:22-23` and `:52-55`, "the tracer could not see ... (Protected)"). Its zone's
  level then never held: ccvcslib had 12 such tests.
- **Results an earlier Jin stored for this reason alone no longer hold a test back.** The test runs at its next
  selection. A test held back for any other reason stays held, including one held for that reason and another
  beside it.
- **"Once per run" now means once per call, one line per cause.** Every runner that met a cause feeds the same line.
  - One line names the test tools that ran untraced (today SwiftPM).
  - One line names each protected program once, whether cargo, pytest or both met it.

## Why

- **The rule already decided the principle.** Rule 11.5 (ruling 59) says Jin never switches off another tool's
  protection to trace, and runs what it cannot trace as it is normally run. The protected program is the same case at
  the grain of one child process.
- **Observed reads are only ever added.** What a test covers comes first from what it is built from and from Ting
  (rule 4.13). Missing one program's reads loses only files that program would have added. Rule 11.5 accepted that
  cost for every Swift test.
- **The old answer asked repositories to change their tests.** A test that never gets a result can never hold, and
  the only way out was to rewrite the test around a traceable copy of the program. Jin does not ask a repository to
  change its layout for the tool (rules 3.3 and 3.8).
- **Two runners, one fact.** When cargo and pytest both meet `/usr/bin/log`, the fact is the same. Two lines, or one
  per test, would repeat it.
- **A stored result made under the old answer is still that answer.** Left alone, it holds the test back until the
  test's inputs change, which may be never. ccvcslib's 12 tests would stay without a result after the fix. Reading
  the stored result strictly means an error only costs a run. A result misread as "protected only" makes the test run
  once more. A result misread as "another reason" stays held, as it was before.

## What it costs

- **A protected program's reads are not observed.** A repository file it reads, and that neither the build nor Ting
  ties to the test, can change without making the result stale.
- **Only the cause "Protected" is covered.** A child the tracer should see and does not is still a tracer fault, and
  the test is still held. That includes a child that did not announce its start.
