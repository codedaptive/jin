# 0093: Every tool fault is logged

- **Date:** 2026-12-18
- **Decided by:** Bob, as house rule 3 point 6 (`~/dev_docs/code-chi.ai/work/METHOD-no-false-stops-2026-12-18.md`):
  "Every tool fault is logged automatically: one line with tool, version, reason, folder and minutes lost, in one
  shared log." Jin's creator gave Jin its part (#11184: "log faults to Dan's shared log"), and Orc-Jin routed it
  (#11186, item 5). The path is Dan's (Orc-Dan #36317, creator #11217). The line is the one Dan's shared lane writes
  (`lib/dan/failures/format_fault_line.py` and its tests, in the `tool-fault-log` request). Designer-Jin wrote the rule
  and settled what Jin counts as a fault, which tool a line names, and what minutes lost means.

## What changed

Rule 13.5 is new, with a feedback row. Every tool fault a call meets is written as one line to
`~/.local/state/code-chi/tool-faults.log`:

- a tool fault is what Jin ends on (exit 4) and what it goes around by a slower path: a wide run because Ting was not
  ready, a store it cannot use, and a program the tracer could not see through a fault of its own (rule 11.5, ADR
  0094);
- the line is written when Jin meets the fault, once per tool and reason in a call, whatever the call's exit code;
- the line is one JSON object: `time`, `tool`, `version`, `reason`, `folder`, `minutes_lost`, at most 2,048 bytes;
- `tool` is `ccting` for a fault in Ting and `ccjin` for every other;
- `minutes_lost` is the time from the start of the call to the fault;
- a log Jin cannot write is said once and changes nothing else.

## Why

- **One log, read by one alert.** Dan's loop reads the log and sends a fast fix to the owning team when the same tool
  and reason come twice in an hour. Jin's lines must be the lines Dan writes, at the same path and under the same
  lock, or the alert cannot read them. So the path ignores `$XDG_STATE_HOME`, which Jin's own state folder follows
  (rule 12.1): Dan's writer does not.
- **Jin writes its own lines.** Jin stays useful alone (it needs no other tool installed), so it cannot call Dan's
  writer, and only Jin sees the slower paths it takes inside a call that exits 0 or 1. A caller that sees a Jin exit
  4 does not need to write a second line for it; two lines for one fault would trip the twice-in-an-hour alert on a
  single fault.
- **The tool at fault, not the tool that met it.** A wide run is Ting's fault met inside Jin. Naming `ccting` sends the
  alert to the team that can fix it. Jin still names no owner (rule 1.4): the line names a tool, and the caller maps
  tools to teams.
- **Written when met, not at the end.** A call killed after it met a fault still leaves the line.
- **Every fault, whatever the exit.** A fault in a call that a failing test ends is still a fault. Without the line,
  the alert would miss faults that happen in calls a test failure decides.
- **Minutes lost is a floor.** Jin knows when the call started and when it met the fault. It does not know what the
  caller does next, so it says only that.
- **The log never stops work.** A log that cannot be written is a tool fault of its own. Logging it would loop, and
  stopping on it would break the rule the log serves. Jin says it once and goes on. The lock wait has a deadline (house
  rule 3 point 3); past it, one append of at most 2,048 bytes still lands whole on a local disk.
- **Tests keep out of the log.** A test that drives Jin to a tool fault would otherwise write a real line, and two in
  an hour would send a false fast fix to Orc-Jin. The path follows the home folder, so a throwaway home keeps it out.

## What it costs

- A person running Jin alone gets a small log in `~/.local/state/code-chi/`, one line per fault. Nothing trims it.
- A form warning, such as a missing level line (rule 3.5), is feedback and is not logged: it is not a tool fault.
  Output held past a program's exit (rule 10.12) is the test's doing, and is not logged either. Nor is a program the
  system protects from tracing, or one a tool's sandbox holds (rule 11.5): those are kept out by design, not by a
  fault.
- The rule reads with the tool-faults table of rule 13.1 and its reason words (house rule 3 item 2, ADR 0092), which
  lands in the same release.
