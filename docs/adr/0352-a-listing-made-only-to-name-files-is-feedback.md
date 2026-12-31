# 0352: A listing made only to name files is feedback

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering core (#43458, false_green_receipt row, Orc #43452). Bob may overturn it.

## What changed

- **Rule 3.5:** a listing Jin makes only to name test files that have no level to run at, which no proof at the asked
  level needs, is part of rule 3.5's feedback. Whatever ends it, its limit or a missing tool included, is one finding
  naming the root and why, never a tool fault and never the call's ending. The files it would have named are not
  named. Rule 3.10's `left-out` still ends the call, since it comes from the file's declaration.

## Why

Rule 3.5 already makes naming such a file feedback, which never changes the exit (rule 13.2). Without this sentence, a
timeout in the listing that does the naming ended a call as `listing-timeout`, exit 4, though every proof the asked
level needs had held. A tool fault is for what Jin cannot go around (rule 13.1). Nothing the call answers rests on this
listing, so Jin goes around any fault in it. The test is what the listing is for, not which fault it met, so a missing
tool is a finding there too: core's pick gated `listing-timeout` alone, which would have left the same listing
changing the exit for one fault and not another.

## What it costs

A file that a failed feedback listing would have named goes unnamed in that call. The next call that lists the root
names it.
