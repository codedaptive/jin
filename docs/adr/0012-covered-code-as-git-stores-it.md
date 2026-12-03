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

## Why
Git for Windows checks text files out with CRLF line ends (`core.autocrlf=true`), while the commit stores LF. The
runner hashed the bytes in the folder, so on Windows:
- a receipt's hash never matched the hash of its commit's blobs;
- `ccjin reproduce --at HEAD` refused with "covered code at the --at commit is not what the receipt ran";
- a sparse folder, whose left-out paths are taken from the commit's blobs, hashed differently from a full one.

That broke three things the spec already required, and it held up Windows CI for 0.5.0. Hashing what git would store
makes the working folder, the commit and a sparse folder agree on every platform. An edit that changes only line ends,
where git would store the same content, no longer makes a check run again.
