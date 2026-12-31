# 0251: A single name asked with ccting grep is split by folder

- **Date:** 2026-12-25
- **Decided by:** Designer-Jin. Coord-edges asked (#30425) and the answer was #30431, which reached the spec in
  dafa938b with no ADR. Coord-edges asked again (#32617) after Kong raised the same finding from ADR 0227; this
  record answers that. Bob was away and may overturn it.

## What changed

- **Rule 7.7, the split of a cut answer.** A later answer Ting cuts short is asked again split by folder only where
  Ting can ask that question of one folder. A question Ting cannot ask of one folder is not split, and its first cut
  answer is final.
- **Rule 7.7, the placement bullet.** This narrows ADR 0227. A single name asked with `ccting query` is still not
  asked again, because that question takes no folder. A single name asked with `ccting grep`, which takes a folder,
  is split like any other cut answer: once, one level deep, in Jin's Ting adapter.
- **Rule 7.7, the same bullet, wording only.** A name in a batch the 60 seconds never reached is cut short and not
  asked again, as ADR 0227 said. The sentence #30431 inserted made it read as split; it now says cut short again.

## Why

- **ADR 0227 rested on a fact that holds only for one command.** It said a single-name question has no folder to
  split by, so asking it again would return the same cut. That is true of `ccting query`. It is not true of
  `ccting grep`, which takes `--in <folder>`: asked of each child folder, a cut answer can come back whole and place
  the name.
- **Placing more names only helps.** A name left cut short runs as a test Jin cannot place, which widens what a change
  reruns. A split that places it, inside the same 60 seconds, costs nothing the rule did not already allow for a batch.

## What it costs

Nothing new in code: the Ting adapter already splits a cut single-name grep (`split_grep.rs`). A name that the split
still leaves cut short is unplaced, as before.
