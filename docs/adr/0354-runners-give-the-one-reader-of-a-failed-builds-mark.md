# 0354: Runners give the one reader of a failed build's mark

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering Orc-Jin (#43566, Kong sev 2 on runners' publish 24542bcc). It replaces
  Designer #43564's "no promise", given before core's use was known. Bob may overturn it.

## What changed

- **Rule 15.14** promises that where its answer travels inside a fault's line, as the mark on a failed build's line,
  runners give the one way to read the line without that mark. Every zone that shows or compares such a line takes it
  from runners, and none reads or removes the mark itself.

## Why

Runners mark a failed build's line so that 15.14's answer, "its root", can be read from it, and give the reader
(`FatalReach::strip_build_failed`). Core's `cut_ending.rs` strips the same mark itself at two places, so the mark's
spelling lived in two zones. A change to it in runners would leave core showing the raw mark in a user's output. Once
a second zone needs a function, house rule 1 puts it where both reach and section 15 promises it, so core calls
runners' reader and the copies go.

## What it costs

Core's two strip sites change to the runners call, in core's next order. The typed alternative, carrying the reach
beside the line instead of inside it, would retire the mark and both functions; it is a planned conversion, not part
of this change.
