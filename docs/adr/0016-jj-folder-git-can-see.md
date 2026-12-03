# 0016: A jj folder must be one git can see

- Date: 2026-12-03
- Decided by: Designer-Jin, on runners' question through Orc-Jin, after Kong asked it in a review. Section 8 already
  read every folder through git, and section 9 already gave "not a git repository" exit 2. This change says plainly
  that a jj workspace that is not colocated is such a folder.

## What changed in the spec
- **Section 8, sparse folders and jj folders.** Jin reads every folder through git: its index, its attributes and the
  form `git add` would store. A jj workspace with no `.git` of its own, one that is not colocated, is not a git
  repository (section 9, exit 2), even where it lies inside another repository's folder. The next step is to run in a
  colocated jj folder or a git checkout.

## Why
Since the covered code has been hashed as git would store it (ADR 0012), every read needs git's index and attributes.
A jj workspace that is not colocated has neither, so the read stopped with "could not list the folder's files".
Runners and Orc-Jin proposed keeping that stop as "could not finish". A stop of that kind exits 5, whose next step is
to run again, and running again never helps here. The folder is the wrong kind for Jin, which section 9 already
answers with exit 2 and a fix.

Reading such a folder would need a jj-only path through ccvcslib, and the spec asks for none. The team's own request
folders are readable today. A workspace inside another repository's folder must not be read as that outer repository:
its commit is jj's, not the outer one's.
