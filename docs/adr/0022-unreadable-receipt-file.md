# 0022: A receipt file that cannot be read

- Date: 2026-12-07
- Decided by: Designer-Jin, on Coord-cli's question of the same day from Kong's finding on the cli squash, while Bob
  is away. Coord-cli's pick taken for `ccjin status`, not for `ccjin checks`.

## What changed in the spec
- **Section 9, after `ccjin clean`'s exit codes.** A paragraph on a receipt file that cannot be read, for a disk
  error, as against one whose text fails its name:
  - it is never exit 2, since it is not shown to be no receipt;
  - `ccjin checks` names it as a problem it could not check and exits 5;
  - `ccjin status` answers from the store, and where it needs the file to name what changed, the check is `unproven`
    (6) with the reason.

## Why
`ccjin checks` exited 2 on such a file and `ccjin status` left it out, so the two verbs disagreed. Exit 2 is for "a
file under `validation/jin/` that is not a receipt", and a file that cannot be read has not been shown to be that.
`ccjin checks` exists to check every receipt file, so passing one it could not read would be "could not finish"
taken as a pass, which the product's rules never allow. `ccjin init` and `ccjin clean` already give 5 for a failed
disk read, so `ccjin checks` does the same. `ccjin status` answers from the store, where a matching receipt needs no
file read, so its answer stands as built.
