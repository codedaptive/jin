# 0164: tests-for keeps a placement until a listing replaces it

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on Coord-runners' #12910 (accept-rows-runners, Orc #12893, cli triage #12889). It
  takes runners' option (a), limited to `tests-for`.

## What changed

- **Rule 9.26.** The placement `tests-for` takes a test's file from is the newest listing's.
  - It stands until a later listing replaces it, even when a file that listing read or was built from has changed
    since.
  - A placement whose file is no longer in the folder is not known, and the test is counted with the tests whose files
    are not known.
  - `tests-for` reads that file's declaration as the file is now.
- **What does not change.** `prove` and `--plan` still place only as 11.6 lets them.

## Why

- **The acceptance case is the spec's own example.** `tests_for_reads_declared_levels_from_the_file`
  (`review_k13.rs:161`) edits a test file's declaration line and expects `tests-for` to read the new level. Under the
  code's rule, any changed made-from row drops the placement (`kept_places.rs:39-48`). So the edit that 9.26 says
  `tests-for` should read is the edit that hides the test from it.
- **`tests-for` runs nothing and lists nothing (9.26).** A placement it drops on a change is one it can never get back
  until a `prove`. Dropping it hides the test from the tool asking; it never makes the answer more correct.
- **Staleness is judged elsewhere.** `tests-for` already filters on stored results recorded on the named file's
  current content, and prints each test's newest outcome as history. The placement only says where the test lives,
  and the edited file still holds it.
- **Why not (c), keeping the placement only when the test's own file changed:** it splits one question by which input
  changed. Any change leaves the old placement the best answer `tests-for` has.
- **Why only `tests-for`:** `prove` and `--plan` can list, or say a listing is owed. A placement from an out-of-date
  listing there would decide what runs.

## What it costs

- After a test moves to another file, `tests-for` names its old file until the next `prove` lists. If that old file
  is gone, the test is counted as not known.
