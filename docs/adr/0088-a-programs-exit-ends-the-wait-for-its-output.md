# 0088: A program's exit ends the wait for its output

- **Date:** 2026-12-18
- **Decided by:** Designer-Jin, on Orc-Jin's request (#11175) for fast fix 2.0.15, after Jin's creator reported the
  fault (routed as #11171). `ccjin prove --level rit` in Dan's integration folder ran 3 h 30 min with no child
  process left. Its threads were blocked reading the standard error of a program that had already exited. It held
  Dan's only landing until Jin's creator ended it.

## What changed

Rule 10.12 is new, with one feedback row.

- Once a program Jin starts has exited, Jin reads its output for at most 2 seconds more, and never past a `--within`
  bound. Then it stops reading.
- What was read, with the exit status, is the program's answer. What came later is not read.
- No run ends as stopped, slow or timed out because its output stayed open.
- The process left holding the output is not stopped for it.
- Each call names, once each, the programs whose output was held and the processes that held it. A process is named
  by program and process id, where the system tells which one held it.

## Why

- **The exit is the answer.** A program's exit status and what it printed before it exited are its answer. A process
  it left running that still holds the output adds nothing that program said: a daemon, a helper a tool leaves on
  purpose, or a server a test started. Waiting for the output to close tied Jin's wait to the life of another
  process. For a daemon, that wait has no end.
- **Not a stop, not an error.** The program finished. Reading the held output as a stop or a time-out would throw
  away a complete answer, and make a result depend on how long a helper lives. Jin has no wall deadline (rules 10.1
  and 10.2), and this bound is none: it ends only a wait for something that is no longer Jin's to wait for.
- **Two seconds.** Once the program has exited, all it wrote is already in the output and is read at once. The two
  seconds only give a slow pipe time to empty. Jin's runners and its Ting client already stop reading a program's
  output 2 seconds after it exits. This rule makes every program Jin starts do the same.
- **Named, not stopped.** Rule 10.10 ends what a test left running only when Jin stops that test. A helper that
  outlives its program may be meant to, such as git's background maintenance or a server that other clients share,
  so stopping it is not Jin's call. Its name is a fact the caller can act on: a test helper that leaks shows up by
  name. A process is not an owner, so naming it keeps rule 1.4.

## What it costs

- Whatever the left process writes to that output after Jin stops reading is lost.
- A program that hands its real work to a background process and exits first is judged by its exit, with only what
  came in by then.
- Up to 2 seconds more for each program whose output is held.
