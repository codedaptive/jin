# 0111: A dispute is kept whole, and init's later Ting questions

- **Date:** 2026-12-18
- **Decided by:** Designer-Jin, on Coord-store's question (#11721) and Coord-cli's (#11725), taking both
  recommendations.

## What changed

- **Rule 12.5.** A dispute is kept whole: every result on its code, the pass included.
- **Rule 10.13's table.** Each later question to Ting has 60 seconds for `init` as for `prove`. Past it, `init` ends
  as the tool fault `ting-not-ready`, since it has no wide run to fall back on. Its 30 seconds are only its wait for
  Ting to catch up.

## Why

- **A dispute is a failure beside a pass on the same code (rule 4.1).** Keeping only the failure would turn it into a
  plain failure and change what rule 4.18 answers for that code. Store's bound already keeps both
  (`cjin-store/src/to_remove.rs:28`).
- **Rule 7.7 gives init no wider path.** The table said only that a late answer makes the run wide, which `init`
  cannot do. A slower Ting question would have had two deadlines, 30 s in the code and 60 s in the table.

## What it costs

A disputed code keeps all its results until `forget`, even when it is no longer among the 5 newest codes.
