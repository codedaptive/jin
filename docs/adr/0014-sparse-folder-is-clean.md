# 0014: A sparse folder with no edits is clean

- Date: 2026-12-02
- Decided by: Designer-Jin, on checks #4762 via Orc-Jin #4763. Section 8 already said that a path a folder's sparse
  patterns leave out is hashed as the folder's commit holds it, and is not the folder's own edit. Section 7 did not
  say what "clean" means.

## What changed in the spec
- **Section 7, the receipt's `code` member.** A folder is clean when it holds no edit of its own against the commit it
  stood on. A tracked path its sparse patterns leave out, whether git's or jj's, is not an edit. So a sparse folder
  with nothing changed inside its patterns is clean. A file git neither tracks nor ignores is the folder's own edit wherever it lies,
  outside the patterns too (runners #4823 via Orc-Jin #4824, the same day): the folder really holds a file its commit
  does not.

## Why
Every v5.5 request folder is a sparse jj folder. Its version-control status listed each path outside the sparse set
as deleted, so every receipt said the folder was not clean, even with an empty working change (receipt
a6d91385b0236ba0). Two things followed: Kong filed a finding on each squash, and `ccjin reproduce` (section 14)
treated each receipt as not reproducible from its commit. Section 8 already counts a left-out path as the commit holds
it, for the hash. Reading "clean" the same way makes the receipt agree with its own hash.

The receipt does not also record that the folder was sparse. A sparse folder and a full one give the same hash for the
same code, so the record would change no answer.
