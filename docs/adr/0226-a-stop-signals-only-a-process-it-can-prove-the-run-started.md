# 0226: a stop signals only a process it can prove the run started

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin, answering Coord-runners #24714 (#24717), where the spec was silent.

## What changed

- **Rule 10.10** gains a clause. Jin signals a process only when it can show the run started it: the process id
  together with its start time, from a record Jin made during the run. That record is a read of the process table, or
  the trace's own record of the process. A process Jin knows of but cannot prove this way is not signalled. The call
  names it once, as a process the run started that may still be running.

## Why

- **The case.** A run's root can exit before Jin's first read of the process table. Then a detached child has no
  recorded birth, and its process id alone may by now belong to another program.
- **Two promises, one of them recoverable.** Rule 10.10 promises that a stop leaves nothing running. Signalling a
  reused id ends a stranger's program, and no later call can undo that. A survivor that Jin names can be ended by the
  caller. So when the two promises clash, proof wins, and the survivor is said rather than hidden (rule 13.3).
- **The trace closes most of the gap.** A traced process gives its own id and start time when the tracer loads in
  it, so a traced orphan proves itself whether or not the root was ever read.

## What it costs

A rare untraced survivor may outlive a stop. When it does, the call names it.
