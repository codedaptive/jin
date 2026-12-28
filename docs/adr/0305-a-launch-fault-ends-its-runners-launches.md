# 0305: A launch fault ends its runner's launches

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Orc-Jin (#41439, launch-tool-fault-halt, from runners #41438). Bob may
  overturn it.

## What changed

- **Rule 10.4:** a tool fault met at a launch of one runner, such as its test tool missing or failing to start, ends
  that runner's launches, and the other runners' launches go on. A tool fault no launch can go around, such as
  `no-temp-folder`, joins the bound, a stop and a store that cannot take a result among what ends every launch.

## Why

Rule 10.4 named no tool fault among what ends launches, while the code halted every launch of the level on one.
Launching again into the same fault costs time and tells nothing, so the runner that met it stops. Another runner's
launches meet nothing of the kind, and a test failure they find is a stop that outranks the fault (rule 9.1). Halting
them as well would turn a call that should end on that failure into a tool fault, and hide the failure until the
tool was fixed. A failed build already ends only its own root for the same reason.

## What it costs

Runners narrows the halt from the level to the runner that met the fault (the schedule, a unit's run and a test run
alone), and keeps the halt of every launch for a fault no launch can go around.
