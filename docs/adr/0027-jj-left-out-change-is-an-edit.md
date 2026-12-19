# 0027: In a jj folder, a change `@` holds to a left-out path is an edit

- Date: 2026-12-08
- Decided by: Designer-Jin, while the owner is away, answering Coord-runners #6747 (raised by Kong's check of runners
  req91). It fixes wording I wrote for ADR 0025.

## What changed in the spec
- **Section 7, the receipt's `code` row.** A tracked path the sparse patterns leave out is not an edit unless a change
  to it is staged, in a git folder, or held in `@` against the commit below it, in a jj folder. So a sparse folder is
  clean only with nothing changed inside its patterns and no such change outside them. The row used to name only
  git's staged case.

## Why
- **The old text said the opposite of the hash for jj.** ADR 0025 qualified the staged case with "in a git folder",
  because staging is git's. That left the jj case reading as "a left-out path is never an edit". But section 8 takes
  a left-out path in a jj folder as `@` holds it, so the hash counts a change `@` holds there. ADR 0014 and ADR 0025
  both made "clean" follow the hash, so that a receipt agrees with its own hash.
- **The commit a jj folder stands on is the one below `@`** (section 14: a receipt made in a jj folder is reproduced
  from the commit below the working change). A change `@` holds is the folder's own change against that commit,
  inside the patterns or out, and inside them it already counted.
- **It is what was built.** runners compares the index, which holds `@`, with `HEAD`, the commit below `@`
  (`sparse_edits.rs`), so such a change is an edit today. Only the text was missing.
