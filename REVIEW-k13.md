# k13 — reject

Reviewed five commits through `e28f5dd3` on `k1`. No uncommitted tracked changes. Two untracked agent worktrees and the `ccsrvlib` symlink remain. Source inspection only. Nothing changed, built or tested. The builder reports 108/108 acceptance cases passing.

## Part A — TRIAL-3

1. **Held.** Swift uses the configured package root.
2. **Partial.** Listing survives missing placements. Incremental selection can still lose those tests.
3. **Held for the trial.** Batched blob reads. Builder reports 44–46 seconds reduced to 2.3–2.5 seconds warm. Receipt comparisons can still repeat batches.
4. **Held for those three files.** Same-harness free-function collisions remain possible.
5. **Held.** Placement guidance and missed declaration line numbers.
6. **Held.** No reference to an absent size line.

Both leftovers held for the reported examples. Undeclared plans remain defective generally, and `proven` still undercounts receipts.

## Part B and Swift

The first two starred k12 fixes hold. The third is partial. Cargo excludes unrelated programs and examples but still combines library and dependency inputs by package.

**Swift does not meet the contract.** XCTest, Swift Testing, parameter aggregation, sandbox preservation, package roots, resources and explicit product aliases look sound on ordinary paths. Jin still confuses directory membership with SwiftPM target membership. Interrupted Swift Testing failures remain vulnerable.

**Rulings 81–85.** 82 and 84 held. 81, 83 and 85 partial.

**Rulings 43–80.** 43, 45, 47, 49–53, 57, 59–60, 62, 65, 71–72, 76 and 80 held on ordinary paths. Remaining rulings qualified below.

**TRIAL-1.** 1 held for reported fixtures/helpers, 2 held, 3 partial, 4–7 held, 8a held for `prove`, 8b–d and 9 held.

**TRIAL-2.** 1 held in trial 3, 2–5 held, 6–7 partial, 8 held.

**Second repository, list one alone.** Python **no**. Swift **no**.

## Trend

The ordinary fault count is falling slightly against k12. Several concrete failures closed, although incomplete fixes and the new target fallback leave substantial risk. The three starred findings are the likeliest weekly Rust/Python encounters.

Paths omit crate prefixes and `src/`.

## List one — ordinary use

- ★ **Must fix** `procedure/prove.rs:112,231` — use known runner inventories for undeclared plans across languages. Stop promising execution for undeclared Python and integration tests.
- ★ **Must fix** `discovery/lib.rs:56`, `verbs/init_listed.rs:24` — persist fatal listing failures before returning, including Cargo compilation failures.
- ★ **Must fix** `cargo/compilation.rs:78`, `file.rs:21`, `cargo_graph.rs:45` — follow actual linked artifacts, eliminating package-wide dependency unions and unrelated library inputs.
- **Must fix** `procedure/scope.rs:97,345` — distinguish adding declarations from changing levels when the destination lacks a receipt. Otherwise both levels can omit the test.
- **Must fix** `procedure/cases.rs:256,282`, `level.rs:165`, `empty.rs:22` — retain target identities and compiled membership. Folder IDs fail the Swift suffix filter, appear deleted and can trigger false empty-file refusals.
- **Must fix** `swift/lib.rs:114`, `package.rs:125` — hash resolved source/resource membership. Unrelated additions and directly excluded files still select tests.

## List two — rare conditions

- **Must fix** `swift/run.rs:143`, `results.rs:114` — preserve interrupted failures with display names, duplicate method names and incomplete parameter output.
- **Must fix** `pytest/reports.py`, `trace.rs` — preserve assertion failures through teardown errors and retain their input evidence after incomplete scans.
- **Must fix** `cargo/place.rs`, `source.rs`, `kept_places.rs` — reject same-harness name guesses, recognize custom modules and migrate legacy binary identities safely.
- **Should fix** `ting-cli/run.rs`, `cargo/list_doctests.rs` — check expiry before spawning.
- **Should fix** `verbs/remaining.rs`, `tests_for.rs` — keep Swift previews write-free, correct obsolete placement guidance and use actual latest placements.
- **Note** `procedure/proven.rs`, `size.rs`, `scope.rs`, `feedback/lib.rs`, `zonemap/examples.rs`, `verbs/init_own.rs` — count held tests and build selections, consolidate batches, report actual memberships, preserve test placement in splits and eliminate approximate classification.