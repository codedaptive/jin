# 0031: Check files as the folder holds them, jj workspaces outside, and tools a pin fixes

- Date: 2026-12-08
- Decided by: Designer-Jin, while the owner is away, answering Orc-Jin (#7255) for three of Kong's spec findings
  (krzxywtw#13, xxqlorpz#5, tkpkmtnw#9). Each writes down a ruling made earlier the same day and built: #6722,
  #6237 and #6506, #6313 and #6326.

## What changed in the spec
- **Section 4, "Rules for the file".** A `jin.toml` is read as the folder holds it: one the sparse patterns leave out
  from the index (git) or `@` (jj); one the folder deleted is not read, its checks are not declared there, and
  where it is the top one, `ccjin init` may propose a new one.
- **Section 8, "Inputs outside the repository".** A jj workspace git cannot see counts by the content of every file
  outside `.jj` that its `.gitignore` files do not ignore, and every file `@` holds. A file it ignores and `@` does
  not hold does not count unless named in `outside` itself. Where the ignore files or jj cannot answer, every file
  outside `.jj` counts.
- **Sections 7 and 8, tools.** A tool whose version a pinning file in the cover fixes (a `pytest` run as
  `<launcher> run pytest` with a lock that names it) is neither asked nor recorded. A `pytest` another launcher
  starts is recorded `(unreadable)` unasked.

## Why
- **A deleted check file is the folder's own edit** (section 8: a tracked path missing inside the patterns is a
  deletion). Reading it from the commit would answer for checks the folder no longer declares. Refusing it would make
  a deletion, an ordinary edit, stop every verb. No note is added for it: the spec has none, and the deletion shows as
  the folder's own change.
- **A jj workspace is a checkout,** and a checkout counts by its commit and its changes not yet committed, which in
  git leaves out what git ignores (the untracked, ignored files). A non-colocated workspace's store does not move with
  `@`, so its content as it stands is the key. A file jj tracks counts even where a `.gitignore` matches it, since
  leaving it out would let an edit to it go unseen and a stale receipt answer. Counting everything when jj or the
  ignore files cannot answer costs a run, never a wrong answer.
- **A pinned pytest is already in the key.** The lock is a pinning file in every cover, so a new pytest is a new
  lock, a new key and a new run (section 8's table: a tool's version reruns only "where the repository does not pin
  it"). Asking it would mean starting the launcher, which may build an environment, and the run and `ccjin status`
  must give the same tools for a receipt to answer. Recording it, as Orc-Jin suggested, was rejected for that reason.
