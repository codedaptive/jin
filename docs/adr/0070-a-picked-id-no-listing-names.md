# 0070: A picked test id that no listing names

- **Date:** 2026-12-17
- **Decided by:** Designer-Jin. Dan asked for it (creator #10405, Orc-Dan #35329), and Orc-Jin brought it
  (#10406). The rulings do not cover the case.
- **Amended:** the same day, at Coord-core's request (#10685), after the core lane's review and Kong found the rule
  silent on two points. The rule now says that a dropped id never goes into a receipt, and which tests count as
  having "no stored result".

## What changed

Rule 6.8 is new. A test may be picked by its own id, for its recorded reads, when no listing names that id any more,
though its file is still there and unchanged. That id is now dropped from the picks, and Jin picks in its place the
tests of that file that the listing names and that have no stored result. The output names both. Before this rule,
`prove` refused with exit 3 (`crates/cjin-procedure/src/level.rs:158-190`), and the only way out was
`--full --zone`. No rule in the spec made that refusal.

- **A dropped id is never carried into a new receipt.** Until now the receipt writer carried it with its old pass
  when its file or target listed no test at all (`crates/cjin-procedure/src/write.rs`, the carry-over loop).
- **"No stored result" means none of any kind.** A test that has a stored result, even a stale one, is not picked in
  the dropped id's place.

## Why

- **The case is common.** pytest's generated parameters (`entry0`, `land0`) get new ids when the data behind them
  changes. On Dan, the refusal held every lane's proof, and the full run it asked for takes about 12,000 tests and
  264 minutes per folder.
- **"Removed" alone leaves a hole.** The data file that renamed the parameters is usually the changed file that
  picked the old id. If the old id is only dropped, the new parameters have no stored result and the change does not
  reach them, so rule 6.7 leaves them alone, and the change goes unproven.
- **Running the whole file reruns too much.** Picking every listed test of the file would rerun siblings whose
  stored results hold, against rule 5.4.
- **The tests with no result are the right set.** They are the ones that stand for the vanished id. When none
  exists, the test was removed and nothing runs, which is what Dan asked for.
- **A receipt names only tests the code has.** A receipt says these tests passed on this code (rule 4.2). An id that
  no listing names is not a test of this code, so carrying its old pass forward claims something about code that is
  not there.
- **A stale result is still a result.** A test with any stored result existed before the change, so it is not the
  new id the vanished one became. Whether a stale result makes it run is for the rules that pick a test for what
  changed (rule 6.4). Counting stale results as "no result" would rerun siblings that rule 6.8 was never meant to
  touch.

## What it costs

- **More can run than the edit touched.** A file whose collection makes new ids for reasons the edit did not touch
  can run every new id in it.
- **The pairing is not one-to-one.** A dropped id is never matched to the one new id that replaced it.
