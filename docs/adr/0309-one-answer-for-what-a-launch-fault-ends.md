# 0309: One answer for what a launch fault ends

- **Date:** 2026-12-28
- **Decided by:** Designer-Jin, answering Orc-Jin (#41566, from runners #41564 on permit-first-ask-set-3 8d497249).
  Bob may overturn it.

## What changed

- **Rule 15.14 (new):** runners gives one answer, for a failed build or a tool fault met at a launch, of what it ends:
  its root, every launch, or its runner, as rule 10.4 says. Every launcher and the procedure take it from there, and
  a new tool fault that no launch can go around is added to it in the same change.

## Why

Rules 10.4 and 11.6 say what each kind of fault ends (ADR 0305), but the launch code and the procedure each worked it
out on their own, and they disagreed. Runners has now made one function that both use. It crosses the line between
two zones, so section 15 promises it, and the promise says it is the only place this is decided. Otherwise the next
fault added to rule 13.1 would be sorted in one copy and not the other.

## What it costs

Nothing beyond what runners built: `cjin_runner::FatalReach::of` is the answer, and core reads it instead of sorting
faults itself.
