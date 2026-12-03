# 0012: The covered code is hashed as git would store it

- Date: 2026-12-02
- Decided by: Designer-Jin, for the 0.5.0 spec, on Coord-cli's question, through Orc-Jin. Nothing new was required: the
  spec already said that committing the same files does not change the hash, that a sparse folder hashes as a full
  one does, and that `ccjin proven` and `ccjin reproduce --at` check the covered code at a commit. This change says
  how all three can hold together.

## What changed in the spec
- **Section 8, the key's "covered code" row.** Kind and content are taken as `git add` would store them from this
  folder. That means after the end-of-line conversion and clean filters set by the repository's attributes and the
  machine's git config. The kind is the one git records, which is the index's where `core.filemode` or
  `core.symlinks` is off. Untracked covered files are hashed the same way. So a checkout with CRLF line ends hashes as
  its LF commit on every platform, and `ccjin proven`, which reads the commit's blobs, gets the same hash.
- **Section 8, the same row, 2026-12-03** (asked by runners, through Orc-Jin; decided by Designer-Jin). A link's
  content is its target, as git stores it, so a link is never followed, and one that points nowhere or at a folder
  hashes as any other. Where git cannot give the stored form, as when a clean filter fails, the files read from the
  folder are hashed by their bytes as they stand. Such a key matches only a receipt made from the same bytes, so the
  cost is a run again, and a receipt `ccjin proven` does not count where the bytes differ from what git stores. It
  never gives a wrong answer. "Could not finish" was the other choice, and it would stop every run in a repository
  where git fails on one file, though the key can still be taken safely. The question came from ccvcslib's
  `uncommitted_paths`: it hashes changed and untracked paths with `git hash-object --stdin-paths`, which follows
  links, so one dangling link fails the whole call. Following a link is not what `git add` does, so that case is a
  defect in the tool. Until it is fixed, the fallback covers it.

## Why
Git for Windows checks text files out with CRLF line ends (`core.autocrlf=true`), while the commit stores LF. The
runner hashed the bytes in the folder, so on Windows:
- a receipt's hash never matched the hash of its commit's blobs;
- `ccjin reproduce --at HEAD` refused with "covered code at the --at commit is not what the receipt ran";
- a sparse folder, whose left-out paths are taken from the commit's blobs, hashed differently from a full one.

That broke three things the spec already required, and it held up Windows CI for 0.5.0. Hashing what git would store
makes the working folder, the commit and a sparse folder agree on every platform. An edit that changes only line ends,
where git would store the same content, no longer makes a check run again.
