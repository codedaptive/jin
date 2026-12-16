# k11 — reject

Reviewed `75b0704e` and `56c88f17` on `k1`. Clean worktree. Source inspection only. Nothing changed, built, tested or started.

## Part A

- **Batching:** Done. The bit-based measurement replaces per-file queries.
- **Progress and initial counts:** Done.
- **Listing costs:** Cargo now omits examples, doctests and traced rebuilds.
- **Scaling:** Partial. Folder consolidation still contains a quadratic scan.
- **Timings:** Builder reports `init` 183→144 seconds and `--undeclared` 582→98 seconds. The latter dropped from 2,672 to 144 Ting calls. The original 7,800-file scale remains unverified.

## Part B and Swift

**Swift does not fully meet the contract.** XCTest, Swift Testing, parameterised results, sandbox preservation, build isolation and resource expansion are implemented. The remaining problems concern target membership, dependency resolution, incremental coverage and failure preservation. Cargo and pytest also retain contract defects.

B1, B3–4 and B6–8 remain partial. B2, B5 and B9 hold for the demonstrated cases.

The builder reports 34/34 contract and 83/83 acceptance tests passing, including both previous regressions. The required failing-on-k10 evidence remains incomplete for compiler grouping, partial-result claims and Swift local dependencies.

**Rulings 70–74:** 71–72 hold. 70, 73–74 remain partial.

**Rulings 43–69:** 45, 47, 49–51, 53, 59, 62 and 65 hold on ordinary paths. The remainder have qualifications below.

**TRIAL-1:** 1 partial (Cargo placement), 2 held, 3 partial (measurement), 4 held, 5 held, 6 held, 7 held, 8 partial (compilation reads and selection counts), 9 held.

**Second repository, based solely on list one:** Python **no**. Swift **no**. Scratch state does not correct selection or coverage.

## Trend

The ordinary fault count is falling, from roughly ten findings per review to five here. Several previous defects have genuinely closed, and unusual layouts and interrupted execution belong in list two. The three starred findings are the likeliest weekly encounters for Rust or Python users.

Paths below are relative to `crates/`, production files under `src/`.

## List one — ordinary use

- ★ **Must fix** `cjin-runner-cargo/cargo_graph.rs:59`, `cjin-procedure/select.rs:101` — restrict build coverage to actual compiler inputs. Editing an unrelated package README can rerun every previously recorded harness.
- ★ **Must fix** `cjin-runner-pytest/results.rs:27` — retain per-node read attribution separately from the shared trace. Changing one test’s data currently selects its siblings.
- ★ **Must fix** `cjin-procedure/cases.rs:93` — distinguish standalone Rust unit-test modules from embedded product tests. An undeclared `src/tests.rs` currently runs as product code.
- **Must fix** `cjin-runner-cargo/selection.rs:103`, `artifacts.rs:107` — preserve reported failures before learning newly launched products and register their compilation inputs separately from runtime reads.
- **Must fix** `cjin-runner-swift/package.rs:148`, `lib.rs:281` — track source/resource membership changes, including additions, and restrict Ting placements to actual target sources.

## List two — rare conditions

- **Must fix** `cjin-runner-cargo/source.rs:23,94` — persist Ting placements across cached inventories. Reject ambiguous `#[path]` and macro placements instead of scoring filenames.
- **Must fix** `cjin-procedure/write.rs:53` — recheck completeness against listed IDs before inheriting it, including newly generated pytest parameters.
- **Must fix** `cjin-launch/lib.rs:82` — drain retained failures after a fatal earlier retry.
- **Must fix** `cjin-runner-swift/run.rs:83–96`, `cjin-runner-pytest/trace.rs` — preserve singleton failures through timeout, stray results and incomplete scans.
- **Must fix** `cjin-runner-swift/manifest.rs:69`, `lib.rs:316` — resolve by-name local products and normalise package identities.
- **Should fix** `cjin-ting-cli/run.rs:23`, `cjin-runner-cargo/list_doctests.rs:48` — check expiry before spawning.
- **Should fix** `cjin/verbs/tests_for.rs:42–55` — use actual declaration files and newest matching observations.
- **Should fix** `cjin/verbs/init_own.rs:102`, `cjin-procedure/size.rs:142` — remove quadratic folder comparisons and count build-selected files.