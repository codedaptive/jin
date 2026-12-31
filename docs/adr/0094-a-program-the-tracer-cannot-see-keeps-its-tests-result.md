# 0094: A program the tracer cannot see keeps its test's result

- **Date:** 2026-12-18
- **Decided by:** Bob, as house rule 3 (`~/dev_docs/code-chi.ai/work/METHOD-no-false-stops-2026-12-18.md`): "Only a
  failing test or a failing build may stop work", and "Untraceable program: keep the result and label it." Jin's
  creator named this case a fast fix (#11226): "a test the runner can't match runs fresh by name and its own result
  stands; an untraceable helper is named, not refused." Orc-Jin asked for the spec line (#11250). Designer-Jin wrote
  it.
- **What was found.** Ccvcslib ran `prove --level zut` on Jin 2.0.13 and hit the same reason twice in an hour.
  - Fourteen tests rerun their own test program, filtered to a helper test (`cap_child`,
    `child_deadline_waiting_for_slot`). Each ended as the error "the runner did not run exactly <test>".
  - One test was held back because "the tracer could not see .../tools/sleep (ReadLost)".
  - The call exited 4, with one test left.

## What changed

- **Rule 11.5.** A program the tracer could not see through a fault of its own no longer holds its test back. "A
  fault of its own" means for any reason other than the system's protection or a tool's sandbox. The test's result
  is stored, and only the reads the tracer missed go unobserved. Each call names each such program once, with the
  reason the tracer gave and the tests whose results stand without those reads. A test an earlier Jin held back for
  this reason alone runs at its next selection. The feedback table gains a row.
- **Rule 5.10.** A test run alone by its name is judged by the run Jin started: its exit code, and its own report of
  the test it was asked for. The test may start its own test program again for a helper, and that run's lines then
  appear inside its output. Those lines are the test's output: they never make its result an error, and they never
  count as tests the run was given. Only a run that reports nothing of the test asked for gives no result for it
  (rule 5.9).

## Why

- **Neither case says the code is wrong.** The tests ran and their programs exited with their outcome. The error and
  the hold came from what Jin could not read: a helper's lines nested in the test's output, and a program the tracer
  missed. Under house rule 3 those take a slower path, and the test's own result is that path.
- **The run Jin started is the authority.** Jin started one run for one test by its name. Its exit code and its own
  report of that test say what happened. Lines that a child of the test printed belong to the test, as any other
  output does.
- **The protected cases already work this way.** A program the system protects (ADR 0072) and a process such a
  program starts (ADR 0083) keep their test's result with their reads unobserved. A fault in the tracer now joins
  them. The difference is the line: it names a fault, with the tracer's reason, so the tracer's owners can see it
  repeat.

## What it costs

- A result can stand without some of its reads. An edit to a file that only the unseen program read does not make
  that result stale, as with a protected program.
- The tracer's faults no longer show as held tests. They show only as the named line, and as the fault log's count
  once rule 13.5 lands (ADR 0093).
