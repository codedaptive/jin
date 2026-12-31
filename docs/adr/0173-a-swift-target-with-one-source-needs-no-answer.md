# 0173: A Swift target with one source needs no answer

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Coord-runners' #13074 (swift-declared-name, 00df2428). It takes option (a), as
  built (`sole_source.rs`).

## What changed

- **Rule 7.6's second paragraph.** A test of a target with only one source belongs to that source whether or not the
  declaration library answered. A test stays a test of its whole target only where the target has more than one
  source and there is no answer.

## Why

- **7.6's first paragraph already said so.** It reads "the one source of its target in which the declaration library
  finds the test's name declared, *or the target's only source*". The second clause needs no answer. The second
  paragraph, written with ADR 0143, did not carve that case out, so the two read as if they disagreed.
- **The answer would add nothing.** With one source there is only one place the test can be declared. Asking the
  library could only confirm it, and its silence (no Ting, or a failed answer) cannot make another file possible.
- **The test gets a file.** Levels and holders read the file, and the file's own declaration line gives the level
  (3.1). A whole-target placement would take the level every declared file of the target shares instead (7.5), which
  for one file is the same level, by a longer road.

## What it costs

None. The code already does it.
