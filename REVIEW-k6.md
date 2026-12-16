# k6 review — reject

Reviewed `45ec007d..2f064f9c` on `k1`. Three commits, clean worktree. Source inspection only. Nothing changed, built, tested or started.

**A stored failure can still disappear. A Python repository can receive a complete receipt without running any tests.**

## Part A

| Item | Verdict |
|---|---|
| 1 | Partial. Uncertainty survives zone selection. Matching failures survive ruling 39, but earlier selection can still exclude them. |
| 2 | Partial. Zone claims accumulate. Sparse file and worktree claims use the index, but existence checks still use disk. |
| 3 | Done. Deleted paths retain membership and repository receipts retain current child receipts. |
| 4 | Partial. Reader filtering and enclosing named roots improved. Global lookups, premature discovery and repository-root matching remain broken. |
| 5 | Done. Receipt deletion and schema advancement share a transaction. |
| 6 | Partial. Existing claims are compared, but missing claims are accepted. |
| 7 | Done. Indexed descending lookup with limit one. |
| 8 | Substantially done. Toolchain supplied and Ting identified. Server ownership remains process-local. |

All eight requested stand-ins are present. The reported test results are builder evidence.

## Rulings

- **43 broken.** Make a partial proof pass. Run full on identical code and fail a previously unselected test. Its failure removes no partial receipt that omitted it. Ordinary proof trusts that receipt again.
- **44 partial.** Creation, comment forms and ordinary placement checks hold. Parent symlinks can escape the repository. Instructions omit tracking the new file before traced discovery.
- **45 broken.** The empty-file check pools changed files across levels. A changed empty `rit` file can refuse a `zut` proof sharing its runner root. Repository-root listings can evade the check entirely.
- **46 broken.** I could finish the demonstrated Cargo map. I could not reliably finish a Python map from this output alone. A `tests/` runner misses sibling `src/` packages. Root and nested units are discarded, file lists truncated, and the no-merge case provides no example table.

## Second repository

**No.** The ordinary-use faults alone disqualify it. Scratch state protects existing evidence but cannot correct selection or certification.

## List one — ordinary use

Paths relative to `crates/`, with Rust production files under `src/`.

- **Must fix** `cjin-procedure/{prove,level}.rs`, `cjin-store-db/receipts.rs` — check matching nonpasses before receipt trust and selection, including omitted tests.
- **Must fix** `cjin-procedure/{scope,cases,empty}.rs` — normalize `.` and trailing slashes consistently. Otherwise pytest IDs disappear and full proofs certify zero tests.
- **Must fix** `cjin-procedure/{scope,cases,select}.rs` — constrain declarations, outside lookups, shared-root collection and uncertain candidates before discovery or builds.
- **Must fix** `cjin-procedure/empty.rs` — check changes against the file’s owning node and requested level only.
- **Must fix** `cjin-procedure/{stored,claimed}.rs` — evaluate sparse `STAT` from indexed existence and preserve lock/toolchain exclusions for `WT`.
- **Must fix** `cjin/verbs/forget.rs` — require every accumulated claim. An older pass covering A cannot dispute a failure covering A+B.
- **Must fix** `cjin-runner-pytest/packages.rs`, `cjin-zonemap/draft.rs` — discover actual project packages independently of test folders and represent every build unit.
- **Should fix** `cjin-zonemap/report.rs` — print all connecting files and unconditional merge/split examples.
- **Should fix** `cjin/verbs/remaining.rs` — include the tracking step.
- **Note** `cjin-runner-cargo/packages.rs` — deduplicate workspaces before invoking metadata. The reported single call contradicts the loop.

## List two — rare conditions

- **Must fix** `cjin/verbs/new_test.rs` — reject parent symlinks escaping the repository or declared zone.
- **Should fix** `cjin/verbs/init.rs` — replace configuration atomically to survive interrupted writes.
- **Should fix** `cjin-acceptance/tests/acceptance/fixture.rs` — isolate Ting’s home and verify shutdown to prevent concurrent processes stopping each other’s server.