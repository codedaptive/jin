# 0220: output says the action; a rule number never stands in for it

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin (#24370), applying the terminology rule Bob set for every team (relayed by creator,
  #24332) to Jin's own output. Wording of the 12.3 feedback row: Designer-Jin (#24365), on Orc-Jin's #24318.

## What changed

- **Rule 13.3, a new paragraph.** Output says what a rule does. In a line, a help text, a fault or a next step, a
  rule's number never stands in for what the rule does; a line that already says the action or the consequence may
  cite the rule after it, as creator asked (#24374). No line uses a label of the team's process. The level words a
  `jin.toml` names are the repository's own words and are printed as written.
- **Wording, no new decision.** The feedback table's row for rule 12.3 says what a damaged record means in each
  verb. In `prove` its tests run fresh. In another verb the record is missing as that verb says: `forget` names it
  and leaves it (rule 9.27), and `show` names it missing (rule 9.28). Before, the row said only that its tests run
  fresh, which is true only where tests run.

## Why

- **The reader has no spec at hand.** A user or an agent reading `prune cannot tell what rule 12.5 keeps` learns
  nothing until they find and read rule 12.5. Bob's rule asks every update to stand on its own, and the next step to
  name the action.
- **The row was true for one verb only.** The hotfix line's per-verb wording (3a0a788a) gave meanings for a store
  Jin cannot use as a whole. On develop that store ends every verb as `store-not-ready`, with that verb's own line
  (rule 7.8), so those meanings are not carried. The row now covers damaged records only, and says what they mean in
  each verb.

## What it costs

Two cli lines say the action in place of the rule number: `crates/cjin/src/verbs/prune.rs:32` and
`crates/cjin/src/verbs/help.rs:72`. The tests that assert those texts change with them. The runners lines that cite
a rule after saying the consequence (`prebuild_roots.rs:26`, `rebuild_once.rs:20`) stay.
