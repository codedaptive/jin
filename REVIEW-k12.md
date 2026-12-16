# k12 — reject

Reviewed `e5cb1c83` and `c8a30040` on `k1`. Clean worktree. Source inspection only. Nothing changed, built, tested or started.

## Part A — TRIAL-2

1. **Partial.** Builder reports k11 took 1,639 seconds and 973 Ting calls on 47 packages. k12 took 450 seconds on all 51. Its advertised ceiling of 625 excludes 386 placement calls. Actual calls already exceed 667.
2. **Held** for `tests.rs` and `*_tests.rs`.
3. **Held** for the declaration commit. Broader exemption unsafe.
4. **Held.** Swift template detected.
5. **Held.** Refusal preserves configuration.
6. **Partial.** The acceptance case requires an earlier `prove`. The trial's failed `init` followed directly by a plan remains uncovered.
7. **Partial.** Two captions fixed. The waste warning still overclaims.
8. **Held.** Stale Ting refusal.

Builder reports 93/93 acceptance cases passing. One of 22 new cases also passed k11. Swift placement lacks its own regression.

## Part B and Swift

**Swift does not meet the contract.** XCTest, Swift Testing, parameter aggregation, sandbox preservation and ordinary local products work structurally. SwiftPM source membership, incremental selection and failure retention remain defective. Cargo and pytest also retain contract defects.

B1, B3–5 partial. B2 held for the specified filenames.

**Rulings 75–80.** 76, 77 and 80 held. 75, 78 and 79 partial.

**Rulings 43–74.** 44–45, 47, 49–51, 53, 57, 59–60, 62, 65 and 71–72 held on ordinary paths. Remaining rulings qualified below.

**TRIAL-1.** 1 held subject to Cargo placement, 2 held, 3 partial, 4–7 held, 8a partial, 8b–d held, 9 held.

**Second repository, from list one alone.** Python **no**. Swift **no**.

## Trend

The ordinary fault count is rising slightly against k11's five. Several previous defects closed, but closer inspection exposed additional inherited faults and declaration handling introduced another. The three starred findings are the likeliest weekly Rust/Python encounters.

Paths omit crate prefixes and `src/`.

## List one — ordinary use

- ★ **Must fix** `procedure/prove.rs:63`, `scope.rs:97` — check applicable unresolved failures before returning success when advancing the base leaves no diff or receipt.
- ★ **Must fix** `cargo/build_cargo.rs:88–99` — distinguish library and binary harness IDs. Identically named targets overwrite one another.
- ★ **Must fix** `cargo/compiled_inputs.rs:19`, `cargo_graph.rs:45` — track linked artifacts individually. Package unions select unrelated binaries and examples.
- **Must fix** `procedure/cases.rs:64,140`, `prove.rs`, `proven.rs` — retain fatal listing failures per target. Refuse unknown coverage without requiring an earlier proof.
- **Must fix** `procedure/level.rs:133` — refuse unexplained missing selected IDs, including regenerated pytest parameters.
- **Must fix** `procedure/scope.rs:286`, `write.rs:53` — revalidate receipt membership when declarations change levels.
- **Must fix** `swift/lib.rs:182`, `procedure/select.rs:89` — compare SwiftPM membership across ancestors. New subfolders escape selection and excluded additions trigger it.
- **Should fix** `verbs/init.rs`, `init_own.rs`, `init_filter.rs` — bound all calls, eliminate approximate classification and quadratic filtering.
- **Should fix** `feedback/lib.rs`, `report/lib.rs`, `zonemap/examples.rs`, `procedure/size.rs` — report actual build memberships, receipt totals, viable splits and build-selection counts.

## List two — rare conditions

- **Must fix** `procedure/declaration_only.rs:16` — exempt only verified declarations, preserving every other byte, including multiline literals.
- **Must fix** `cargo/selection.rs:111`, `artifacts.rs` — retain failures before preparation or learning can fail, including producer inputs.
- **Must fix** `cargo/source.rs`, `cases/test_module.rs` — bind placements to inventories, reject ambiguous guesses and recognize standalone custom modules.
- **Must fix** `swift/package.rs`, `manifest.rs` — exclude resources from declaration placement and resolve aliases against exported products.
- **Must fix** `swift/run.rs`, `pytest/results.rs`, `runner/limits.rs` — preserve reported failures through interrupted processing and require exact singleton results.
- **Should fix** `ting-cli/run.rs`, `cargo/list_doctests.rs` — check expiry before spawning.
- **Should fix** `verbs/tests_for.rs`, `remaining.rs` — use latest actual placements and keep Swift `--print` write-free.