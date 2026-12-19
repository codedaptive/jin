# 0033: Outside inputs: a .jj of any type, a .git git passes over, and a checkout under an ignored folder

- Date: 2026-12-09
- Decided by: Designer-Jin, while the owner is away, answering Orc-Jin (#7437) on three of Kong's spec findings on
  runners (rnuxsxyy#4, #5, #6, raised in runners #7434). Runners' picks, backed by Orc-Jin.

## What changed in the spec
- **Section 8, "Inputs outside the repository".**
  - A `.jj` entry of any type, a folder, a file or a link, is never read. The line said "a `.jj` folder".
  - A folder whose `.git` git passes over as no repository, such as an empty or broken one, holds no store. It is read
    as any other folder, its `.git` included.
  - In a jj workspace git cannot see, a checkout or a git store under a folder its `.gitignore` files ignore counts
    no more than an ignored file.

## Why
- **A `.jj` of any type.** jj keeps its own state under that name, and ccvcslib's ignored-file list skips the name at
  any type and depth. One rule for the walk and the list means one answer. A link named `.jj` that points at a store
  must not be read, and a plain file of that name is a corner nobody uses.
- **A `.git` git passes over.** Git reads no commit from it, so there is nothing to count it by. Reading its files as
  content can only cost a run, never let a stale receipt answer. That is the rule the same line already uses where the
  ignore files or jj cannot answer. Any other git error still stops the read, naming the entry.
- **A checkout under an ignored folder.** The line already says an ignored file counts no more than one a git checkout
  ignores. In a git checkout, the changes are the tracked diff and the untracked files not ignored, so a checkout
  under an ignored folder counts for nothing there. A jj workspace mirrors that. Ignored folders hold caches and
  build output, such as a virtual environment holding an editable checkout, and counting them would rerun checks for
  nothing.
- **Code.** The first two are built as written. For the third, the code today counts such a checkout by its commit,
  because ccvcslib's list names files only and never enters a folder holding a `.git`. That costs runs, never a wrong
  answer, so the fix waits on nothing.
