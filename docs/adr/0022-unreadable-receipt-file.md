# 0022: A receipt file that cannot be read

- Date: 2026-12-07
- Decided by: Designer-Jin, on Coord-cli's question of the same day from Kong's finding on the cli squash, while the owner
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

## Added the same day
- **Section 9, the same paragraph: `ccjin proven`.** It reads the receipts from the commit and exits 5, naming the
  file, when it cannot read one there. Unlike `ccjin status`, it has no key comparison that already settles the
  answer: the receipt it cannot read might be the proof, so it cannot vouch for the commit. It had exited 2.
- **Section 7, the store: a store copy is checked when the index is built.** A copy that is not a receipt is passed
  over and noted, and the directory's receipt answers in its place. This follows from "delete the store and no answer
  changes": a bad copy must change no answer either. A copy that goes bad after the index is built is not rechecked
  on each call, since that would read every copy every time, the cost the memory fix removes; the answer stays right
  meanwhile, and the next rebuild notes it.
