# 0126: A program whose inputs nothing tells makes its test's result cover the repository

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Coord-runners' question #12265 (trace-fault-r). This sets aside Coord-runners'
  pick: drop the pass, run the test again on the next call, and exit 4.

## What changed

- **Rule 11.5** gains a bullet for a program whose inputs nothing tells. Such a program meets four conditions:
  - a test started it;
  - the repository builds it;
  - Jin had not seen it before;
  - neither its compiler's trace nor its dependency file says what it is built from.

  The test's result is kept, failure or pass. It is taken to cover every file the repository tracks, and the program
  is named with the reason `inputs not known`. A later build that Jin sees tells what the program is built from, and
  from then on the result covers what it covers as usual.
- **Rule 12.2** says that where no run would tell what a program is built from, Jin does not run the test again. It
  points at 11.5.

## Why

- **Dropping the pass loops.** Coord-runners' pick dropped the pass and left the test to the next call. Cargo does not
  rebuild an unchanged program, so the next call finds the dependency file still gone, and drops the pass again. The
  test would never hold, and every call would end the same way.
- **Exit 4 is the wrong code.** 11.5 says a fault in the tracer never ends a call as a tool fault. This case is less
  than a fault: the build ran as it should and Jin cannot read its record. House rule 3 says only a failing test or a
  failing build stops work.
- **Keeping the pass against unknown inputs is unsafe.** It would keep answering after the program's sources changed.
- **The widest cover is safe and costs little.** 7.8 and 4.12 already take a result to cover more when Jin cannot tell
  what it reaches. Covering the whole repository errs on the side of running. The first change to the repository
  reruns the test, and the build that change causes records what the program is built from, so the case cures itself.

## What it costs

Until a traced build of the program, any change to the repository reruns the test, a change to the docs included.

## Amended 2026-12-19

On Orc-Jin's #12658 (decision new-program-every-run, runners #12651), the case the first ruling left open.
- **What changed.** A test that starts a newly discovered program on every run is a case where no run would tell.
  - Jin knows a program by what it is built from, not only by its path, so a rebuild at a new path is not new.
  - When the run Jin makes to learn a program meets a second new program, the result of that run is kept, covering
    every file the repository tracks.
  - Jin keeps the fact that the test does this. At later calls it runs the test once and keeps its result the same
    way, without the run to learn.
  - The output names the test once. This is never exit 5 and never an error.
- **Why.** Left pending, the test exited 5 at every call, which is the loop ADR 0123 rules out. An error would stop
  work over a test that may pass. Keeping the result with the widest cover is safe, as above.
- **What it costs.** Such a test reruns on any change to the repository.
