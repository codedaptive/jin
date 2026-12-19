# 0026: Jin's own files are not the folder's edit

- Date: 2026-12-08
- Decided by: Designer-Jin, while the owner is away, answering Orc-Jin #6693 (from cli wo-cli-115, #6692). It fixes the
  clause on untracked files that ADR 0014 added, which was mine.

## What changed in the spec
- **Section 7, the receipt's `code` row.** Nothing under `validation/jin/` or `.jin/` is an edit when a receipt says
  whether its folder was clean, whoever wrote or removed it. Until now a new receipt there fell under "a file git
  neither tracks nor ignores is the folder's own edit", and a receipt removed from there was a deletion.

## Why
- **One run made the next one unclean.** A whole run writes its receipt into `validation/jin/` and removes the
  check's receipts made under another key (section 7). Until they are committed, the new file is untracked and the
  removed one is a deletion. So every check that ran after another in the same folder recorded `clean: false`, on a
  commit nobody had edited: every G4 cli-accept-support receipt after cli-zone did (Orc-Jin #6693). Kong filed a
  finding on each squash for it, and `ccjin reproduce` (section 14) says of such a receipt that it cannot be
  reproduced from its commit. ADR 0014 was written to end that same harm for sparse folders; here it came back from
  Jin's own files.
- **They are not code.** Section 7 leaves `validation/jin/` and `.jin/` out of every cover, so that the commit that
  carries a receipt is still exactly the code the receipt is about, and a commit can hold the proof of itself. A
  learning run sets them apart the same way (section 8). Counting them as an edit said the folder differed from its
  commit when only Jin's records did.
- **Nothing is lost.** No key takes in these paths, so a change under them cannot change what any check proved. A
  receipt edited by hand fails its signature and counts as absent (section 7, guard 4). A check file is not one of
  them: an edit to a `jin.toml` is still the folder's own edit.

This narrows ADR 0014's clause for these two folders only.
