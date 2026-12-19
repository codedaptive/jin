# 0025: A path a sparse git folder leaves out is keyed as its index holds it

- Date: 2026-12-08
- Decided by: Designer-Jin, while the owner is away, answering Orc-Jin #6422 (from runners #6421) and Coord-runners #6507.
  Kong's review of the orc squash that carried the first line asked for this record and for the jj wording below.

## What changed in the spec
- **Section 8, the sparse folder paragraph.** In a git folder, a path the sparse patterns leave out is hashed as the
  folder's index holds it: its commit with any change staged there, which is the folder's own edit. It used to say
  "as the folder's commit holds it".
- **The same paragraph, for jj.** The sentence that keys a left-out path by `@` now begins "In a jj folder", so it no
  longer reads as covering git folders too. A jj folder is keyed as before.
- **Section 7, the receipt's `code` row.** A tracked path the sparse patterns leave out is not an edit "unless, in a
  git folder, a change to it is staged". So a folder with such a staged change is not clean. The row used to say
  only that a left-out path is not an edit, which meant the path being left out, and after the change above it read
  as if a staged change there were none.

## Why
The two readings differ only for a left-out path with a staged change. Such a change comes from `git add --sparse`,
from `git update-index`, or from a change staged before the patterns were narrowed.

- **A staged change is the folder's own edit.** The paragraph's first sentence takes the hash from git's tree plus
  the folder's own edits. Keyed by the commit, a folder with such a change would hash as if the change were not
  there. `ccjin status` could then answer from a receipt made for the commit, and `ccjin run` would not run, on code
  that is not what the folder holds.
- **It is git's stored form.** Section 8 takes each covered file's content as `git add` would store it. A staged
  change is what `git add` did store, and the index holds it.
- **It is what was built.** runners keys a left-out path by its index entry (`absence.rs`), and a test with a staged
  edit pins it. Keying by the commit would have meant changing working code to give a worse answer.
- **Clean follows the hash.** ADR 0014 read "clean" the way section 8 hashes a left-out path, so that a receipt
  agrees with its own hash. The hash now counts a staged change there, so clean does too. This narrows ADR 0014 for
  that one case.
