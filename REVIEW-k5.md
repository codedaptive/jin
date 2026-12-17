# k5 review — reject

Reviewed `6e9031ed..b6a8bb0f` on `k1`. Two commits, clean worktree. Source inspection only. Nothing changed, built, tested or started.

**A failed test can disappear on the next proof of identical code. A repository result can answer for a combination of zone contents it never passed.**

## Part A

| Item | Verdict |
|---|---|
| 1 | Partial. Cumulative file claims fixed. Zone claims and sparse files remain unsound. |
| 2 | Done. Failed listings block even with zero known IDs. |
| 3 | Partial. Repository-relative changes and outside-only changes work with existing receipts. Deleted files lose zone membership. |
| 4 | Done. Refused saves produce nonzero exits. |
| 5 | Partial. Normal upgrade works. Interrupted upgrade can expose obsolete receipts. |
| 6 | Partial. Workspace build removed. Scope leaks remain. |
| 7 | Partial. Uncertainty handling can lose failures. Unzoned noise fixed. |
| 8 | Done for production faults and receipt sequencing. |
| 9 | Done. Clean checked-out links validated. |
| 10 | Done. Selected inline files only. |
| 11 | Done. Unzoned count restored. |
| 12 | Done. Both suites declare `rit`. |
| 13 | Done for the reported `.jin` refusal. |

All six requested stand-in cases are present.

## Rulings

- **39 broken.** An uncertain first execution that fails without reading the changed file acquires other recorded reads. The identical retry excludes it before judging its failure and can write a passing receipt. Repository selection also promotes uncertain files to whole-file selections.
- **40 held.**
- **41 partial.** Schema advancement precedes receipt deletion.
- **42 partial.** Explicit package builds work, but discovery can build packages before eliminating wrong-level and uncertain candidates.
- **30 broken.** Global declarations, untouched receipt states, outside hashes and unrelated reader IDs are examined.
- **31 held.** Runner listings determine membership.
- **32 broken.** Sparse claims use filesystem absence instead of index content.
- **33 held** for ordinary file and individual-reader selection.
- **34 broken.** A runner root containing a narrower zone is skipped, permitting an empty complete receipt.
- **35 held** for recorded nonpasses under the current schema.
- **36, 37, 38 held** in the inspected paths.

## Five runs

1. **Correct.** Seven tree, three receipt and seven report tests. Fresh uncertain tests qualify.
2. **Correct.** Matching receipt, zero executions or individual answers.
3. **Correct given the reported reads.** Seven rerun, ten retained.
4. **Correct.** Edited-content receipt reused. Model has no declared `zit` tests.
5. **Mixed.** Both zones belong in scope. Eight zone passes, 51 repository results and one refusal account for the batch. Exit 3 and withholding the repository receipt are correct. The 37-file selection cannot be certified because zone fallback discards uncertainty. The toolchain explanation is plausible. The concurrency fixture explicitly waits for its children, so the leftover-process cause remains unproved.

Timings and live Ting answers are builder evidence.

## Second repository

**No.** Close the following must-fix cases first. Paths relative to `crates/`.

- **Must fix** `cjin-procedure/src/{cases,select}.rs` — preserve matching nonpasses through uncertainty filtering and retain uncertainty through zone fallback.
- **Must fix** `cjin-procedure/src/stored.rs` — accumulate `NODE` claims alongside `CLAIM`. Otherwise A1/B0 can answer A1/B1 after A2/B1. Use indexed sparse states.
- **Must fix** `cjin-procedure/src/{scope,write}.rs` — resolve deleted paths against declared zones and retain required child dependencies.
- **Must fix** `cjin-procedure/src/{scope,cases,select}.rs` — constrain lookups before discovery, support enclosing runner roots and filter reader IDs before building.
- **Must fix** `cjin-store-db/src/{lib,schema,upgrade}.rs` — make receipt invalidation atomic with migration.
- **Must fix** `cjin/src/verbs/forget.rs` — compare claims and zone hashes before combining observations. Different code can manufacture a dispute.
- **Should fix** `cjin-store-db/src/history.rs` — replace the unused full invocation scan with indexed latest-row retrieval.
- **Should fix** `cjin-acceptance/tests/acceptance/{fixture,concurrency}.rs` — supply the toolchain and establish which descendant survives.