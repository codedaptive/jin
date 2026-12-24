# 0237: a build's rewrite is known by a record taken after the build

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin, answering Coord-runners #25625 (#25631). It settles a Kong sev 1 and a review sev 2
  on the runners' change edit-same-bytes, where the spec promised more than Jin can see.

## What changed

- **Rule 12.2 says how Jin knows that the build wrote a file.** Right after each build it ran, Jin records the
  change time and identity of each file the build wrote. Later, the file counts as the build's only while both still
  match that record exactly, with no margin.
- **Whole-second stamps.** Where times are stamped in whole seconds, Jin takes the record only once the clock is more
  than 2 seconds past the stamp.
- **No change time.** On a system that gives none, such as Windows, the record holds the modified time, and the bytes
  are compared afresh.
- **The mode counts like the bytes.** A build's write that leaves the same bytes and the same mode as before the run
  is no change. Another mode is a change.
- **The limit is stated.** A write by anything else during the build that leaves the bytes the build wrote is not
  seen.

## Why

- **The old gate erred both ways.** It dated a change against the end of the build trace, with the margin:
  - a write by anything else after the build wrote the file, but before the build ended, was cleared (Kong, sev 1);
  - the build's own write inside the margin counted as a change (review, sev 2).
- **A stamp compared with itself needs no margin.** Margins exist to order a time against a clock. Matching a
  recorded stamp exactly avoids both errors after the record.
- **Whole-second stamps break exact matching.** A later write in the same second keeps the same stamp. Waiting past
  the coarse margin before recording closes that.
- **A mode rule that ignored the bytes would undo the rule.** Cargo copies a program along with its mode. Counting
  every such copy as a change would mean no run was ever kept where Cargo rebuilt a build script.
- **The promise "nothing else wrote" could not be kept inside the build.** The trace shows which files the build
  wrote and when the build ended, not when each write happened. Stating the limit is honest. The tests a run keeps
  start only after the build, as the launch permit says (rule 15.3), and every write from the record on is seen.

## What it costs

- **A short wait on coarse file systems.** Each build there waits at most 2 seconds before its record.
- **An exotic false green stays possible.** It needs something else to write a file during the build and then
  restore the exact bytes the build wrote, while another file's tests read it. If that is ever seen, it is a finding
  for the designer, and Bob may overturn this.
