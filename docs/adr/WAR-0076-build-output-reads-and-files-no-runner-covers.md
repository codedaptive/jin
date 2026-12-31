# WAR-0076: Reads of a dependency's build output are attributed; a changed file no runner covers is refused
- **Date:** 2026-12-17. **Was:** ADR 0076. **Decided by:** Jin's creator, with Bob's go, as a hotfix (creator #10542, from Dan-Creator); written into the spec by Designer-Jin at Orc-Jin's request (#10545).

## What it works around, and why
This WAR covers two parts of ADR 0076: the dropped read of a registry or git-source package's build output, and the 0-test receipts that keep answering.
Rule 11.9 stays a decision: a changed Rust, Python or Swift file that no runner covers makes `prove` and `--plan` refuse with exit 3. Kong calls it a tightening.
The case was moot's G7: sqlcipher read openssl-sys headers out of the build folder.
Rule 11.8 attributes a build-folder read to the unit that made the file.
A read of a registry or git-source package's output is dropped, on the ground that the lock file pins it (rule 8.1; Orc-Jin #10553, runners #10552, req173).
The ADR also says: "Receipts already written stand. Moot's 0-test receipts match their code and keep answering until that code changes (rule 5.1)".

## What could go wrong while it stays in
The dropped read is no input of the result.
The Designer's reading is that nothing ties it to its lock-file entry, so a changed entry does not make the result stale through this read. The user is then told a test is proven from a result that read other headers.
A 0-test receipt written under the fault still answers. The user is told a node is proven by a receipt that covers no test, until that node's code changes.

## The proper fix, and its owner
Remove the 0-test receipts written under the fault.
Tie a registry build-output read to its lock-file entry, so a changed entry makes the result stale.
Owner: runners for the lock-file tie (`crates/cjin-runner-cargo`); store for removing the 0-test receipts.

## The files that implement it
Paths are at branch stack/cleanup. The dropped read is confirmed by reading the code.
- `crates/cjin-runner-cargo/src/build_files.rs`: `enum Producer { Units(...), Pinned, Unknown }`; a file made by a `Producer::Pinned` package gives no rows (`Ok(&[])`); a path outside the build folder is passed over when `pinned_elsewhere` answers for it.
- `crates/cjin-runner-cargo/src/pinned_elsewhere.rs`: decides that a path belongs to a pinned package elsewhere.

The standing 0-test receipts have no code of their own. They stand by rule 5.1, so there is no file to list for that part.
