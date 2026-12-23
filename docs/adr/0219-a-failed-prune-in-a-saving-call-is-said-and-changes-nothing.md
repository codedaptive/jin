# 0219: a failed prune in a saving call is said and changes nothing

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin (#24225), on Orc-Jin's #24213 (fact f85cdfef), from cli's findings on squash wloxytqu
  (#13, #19, #24). Cli's pick on #13 was taken.

## What changed

- **Rule 12.5, a new bullet.** A saving call prunes only after its saves. When the store refuses or fails that prune,
  the call says so in one line with the reason. That line is feedback, never a fault: what the call saved stands, its
  exit code does not change, and what the prune did not remove waits for the next prune.
- **Rule 12.5, the git bullet.** A call told to stop while it asks git for the live folders and branches counts git's
  call among the runs it ended and exits 5 (rule 10.10). This was already rule 10.10; it is now said where the git
  question is.
- **The feedback table** gains a row for the failed prune.
- **Wording, no new decision.** The `git` rows of the fault table and of rule 10.13's deadline table name the two
  calls they do not cover: `prune` ends as `store-not-ready` when git does not name the live set (rule 9.29), and a
  saving call's prune then prunes nothing and is never a fault (rule 12.5). Rule 7.8 says plainly that on exit 1 the
  `store not ready, results not kept` line is named before the stop line, as rule 9.1 orders it.

## Why

- **Nothing is lost.** The prune runs after the call's saves, so its failure cannot cost a result or a receipt. Rule
  7.8's ending (`store-not-ready`, `results not kept`) would say something false and turn a proven call into a fault.
- **It is never silent.** A store that failed in the prune may fail the next call too, so the caller is told once.
  The next call that meets the failure reports it under rule 7.8.
- **It matches the prune's other edges.** Git not answering the live-set question prunes nothing and is never a
  fault (rule 12.5), and compaction that fails in `prune` is said and is never a fault (rule 9.29).
- **The fault table contradicted rule 9.29.** Its `git` row made every failed git call the fault `git`, while rule
  9.29 makes the live-set question in `prune` `store-not-ready` and rule 12.5 makes it no fault in a saving call.

## What it costs

Cli prints one feedback line where it now drops the failure (`crates/cjin/src/prune_saved.rs`). Core's forward of
the prune through the missing-store wrapper must not turn that failure into the call ending `store-not-ready`.
