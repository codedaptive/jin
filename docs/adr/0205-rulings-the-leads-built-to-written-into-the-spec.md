# 0205: Rulings the leads built to, written into the spec

- **Date:** 2026-12-22
- **Decided by:** Designer-Jin, in rulings made from 2026-12-20 to 2026-12-22 as each lane asked. The leads built to
  them from the messages; Kong asked for the text (store #20728). The text was held for a stop on spec edits that
  never existed (creator #21781, Orc #21783). None of this changes what Jin does: each item writes down what the code
  was already built to.

## What changed

- **12.5:** ties for second place keep every tied code; skips are kept by the same two-code rule. Only the newest
  pass and the newest skip, by time, keep their output, with every row tied at that time; a code kept only by a tie
  keeps its results, not their pass output; an output not kept is empty text (#20430, #20442, #20552, #20665). An
  old-style skip is recognised on the whole output and stored as skipped before the cut; a stored error carrying the
  cut marker stays an error (#20562, #20665).
- **12.3:** `prove`'s line `result Jin cannot read (<reason>; <reason>)`, once per test (#20553). Which unreadable
  records are named, newest first, and which are passed over; a keyless record named once under each key it makes
  missing; a store failure in that walk is `store-not-ready` (#20899, #21613, store #20935).
- **9.27:** `forget` prints one line per key with every unreadable record's reason (#20608); a key whose newest record
  cannot be read still has its older readable errors and disputes cleared (#21584).
- **9.21, 7.5:** `init --undeclared` names each target's unplaced tests, 10 then `and <n> more`; 7.5's count once per
  run is `prove`'s (#20507, #20616, #20689).
- **10.11:** the not-shown line names characters cut when stored (#20643); a why carrying a test's output, and a
  listing's diagnosis, are bounded the same way in text and `--json` (#21329, #21442).
- **10.5:** a bound that passes before the work starts is `no-progress`, with no bound line before `jin.toml` is read
  (#20515, #20588).
- **7.7:** a reindex takes the place of further catching up: one wait holds at most one sync, then one index (#20399,
  #20720). A Ting wait the bound cuts strictly before its end is a stop at the bound; a tie is Ting not ready (#20087,
  #20114, #20148).
- **9.5, 9.8:** a read-only open of the store writes nothing (#20005, #20115).
- **13 feedback:** a test that gave the same fault on two consecutive attempts (#20966).
- **8.4, 8.5:** a file reached through a linked subfolder is named by its path under the declared folder (Orc
  #21115); which results carry a declared folder, and that adds and removes make them stale (#21169, #21698).
- **8.6:** a receipt saved again carries the values of the run that saved it (#21526).
- **11.6:** a listing that fails for a reason Jin cannot name is a stop, exit 1 (#14632, #21329).
- **9.6:** the changed-folder why in the singular (Orc #21404).

## Why

- **Build from the spec, not from messages.** Each ruling answered one lane, and the next lane, Kong or the docs seat
  could only find it by searching the channel. Written once in the spec, it binds every reader the same way.

## What it costs

Nothing in the code. The stop-kind ADR a fix-forward once asked for is not here: that finding is no longer open.
