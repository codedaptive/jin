# k15 — reject

Reviewed `0608e360` on `k1`. Clean worktree. Source inspection only. Nothing changed, built or tested.

## Part A

| Item | Verdict |
|---|---|
| 1 | Partial. Correctly traced to k13’s unbounded SQL expression. The 2,000-path and 2,000-file case exists. Cargo command lines remain unbounded. |
| 2 | Partial. Launch counting and individual timeouts improved. The first launch can still be denied twice. |
| 3 | Partial. Ordinary Swift helpers are covered. Process polling cannot guarantee containment. |
| 4 | Partial. The single-source Swift case works. Multiple identifiable holders and Cargo remain defective. |
| 5 | Partial. Folder compression works. Split advice still mistakes fixtures for product code. |

## Part B and Swift

Of k14’s seven must-fixes, **2 and 6 hold** for the demonstrated cases. **1, 3–5 and 7 remain partial.**

Swift does not yet meet the runner contract. XCTest, Swift Testing, package roots, sandbox preservation and ordinary result ordering look sound. SwiftPM target membership, unplaced-test ownership and interrupted parameterised results remain defective.

**Rulings 86–90:** all partial.

**Rulings 43–85:** qualified or broken — 43–46, 48–52, 54–56, 61, 63–64, 67–70, 72–75, 77–79, 81 and 83. The remainder hold on inspected ordinary paths. No ruling needs reopening.

**Trial defects**

- **TRIAL-1:** 1–2 held, 3 partial (splitting), 4–7 held, 8a–d and 9 held.
- **TRIAL-2:** 1 held by trial 3 evidence, 2 held for execution, 3 partial with existing receipts, 4–5 held, 6–7 partial, 8 held.
- **TRIAL-3:** 1–6 held for the reported cases. Item 2 still has declaration gaps.
- **TRIAL-4:** 1 held for SQLite, 2–5 partial as above, 6 held (correct refusal).

**Second repository, list one alone:** Python **no**. Swift **no**.

## Trend

The ordinary fault count is falling slightly against k14. Two substantial defects closed, while several fixes cover only their demonstrated examples. The three starred findings are the likeliest weekly Rust/Python encounters.

Paths omit crate prefixes and `src/`.

## List one — ordinary use

- ★ **Must fix** `procedure/known.rs:44–69`, `prove.rs:256` — require current inventories for positive and negative answers. An unchanged directory listing cannot prove an edited helper still contains no tests. Filter refused IDs too.
- ★ **Must fix** `procedure/scope.rs:359–375` — distinguish an initial declaration from a level move when another level has a receipt. Missing previous declarations currently select unrelated tests.
- ★ **Must fix** `cargo/source.rs`, `workspace_meta.rs` — prevent stale-placement lookups during plans from invoking unrestricted Cargo metadata, which can update lockfiles.
- **Must fix** `procedure/stored.rs:149–163` — persist resolved Swift membership. After committing an unrelated addition, an empty base delta can invalidate a matching failure without selecting its test.
- **Must fix** `procedure/select.rs:124` — combine direct and descendant changes. A direct README addition suppresses checking a new source in a new subfolder.
- **Must fix** `procedure/scope.rs`, `cases.rs`, `empty.rs` — derive ownership, level and eligibility from compiled target members.
- **Must fix** `verbs/init.rs:240–256`, `init_listed.rs` — emit each independently identifiable holder, deduplicate declarations and batch Ting lookups.
- **Should fix** `zonemap/beside.rs`, `examples.rs` — preserve unassigned files and measured test-to-code relationships when compressing or splitting.

## List two — rare conditions

- **Must fix** `runner/family.rs`, `bounded.rs` — contain detached descendants, verify process identity before signalling and confirm termination.
- **Must fix** `launch/schedule.rs:75–81`, `prove/bound.rs` — consume first-launch permission only on actual dispatch.
- **Must fix** `swift/console.rs`, `results.rs`, `procedure/level.rs` — reconcile incomplete XML with console failures and attach claims to bounded results.
- **Must fix** `cargo/rebuild.rs`, `list_doctests.rs` — batch package arguments.
- **Should fix** `cargo/source.rs`, `cargo_graph.rs` — migrate legacy identities and eliminate package-wide fallback.
- **Note** `acceptance/tests/acceptance/trial4.rs` — reconcile the report’s 16 new tests with 15 added test functions.