# 0124: A process a run left running is ended, and never changes the answer

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Coord-runners' question (#12208, for Orc #12203). It takes all three of the
  runners' picks.

## What changed

- **Rule 10.12** gains two bullets.
  - A process a run left running never changes the answer. This holds whether or not it held the output. A test's
    outcome, a listing and a build are judged by what was read and by the exit status. A leftover never makes a test
    pending, a listing pending or a build failed.
  - When a traced test run, listing or build ends on its own, Jin ends every process it left running once its output
    has been read, as 10.10 does for a stopped test. This is not said. Only a process that held the output is named,
    on 10.12's existing line. A git or Ting call is not traced, so what it leaves is left.

## Why

- **Exit 5 and pending mean that repeating finishes the work (ADR 0123).** A test, listing or build that leaves a
  child would leave it again on every call. Holding its result pending, or failing the build, would send the caller
  round the same command for ever. The code did both: cjin-runner-pytest's listing went Pending on leftovers, and
  rebuild failed on them.
- **Jin removes what it started and nothing else.** A daemon a test started must not outlive the call. The spec said
  this only for a test Jin stops (10.10). The code's tree stop after a test that ended on its own was right, but no
  rule said so.
- **One line for what the user can act on.** A held output explains a lost tail of output, so it is named. A child
  that held nothing cost the user nothing, so a line for it would only be noise.

## What it costs

A test that relies on a background process outliving it loses that process when the test ends. That is the case the
rule exists to prevent.
