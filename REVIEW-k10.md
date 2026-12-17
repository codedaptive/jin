# k10 — reject

Reviewed `04466718` and `3f82b166` on `k1`, including the surrounding implementation. Clean worktree. Source inspection only. Nothing changed, built, tested or started.

## Part A

| Item | Verdict |
|---|---|
| 1 | Partial. Runner inventories replace filename guesses, but Cargo still guesses declaration locations. |
| 2 | Done for first-run scheduling. Deadline enforcement remains incomplete. |
| 3 | Partial. Better merge advice and level selection. Measurement still misclassifies some files. Builder reports no merges on either scratch map. |
| 4 | Done for the demonstrated roots, help, migration and enclosing build directory. |
| 5 | Partial. Plan and package feedback improved. Compilation inputs still leak into reads. |
| 6 | Done. Existing zone maps survive reruns. |

## Swift and Part B

**Swift does not meet the contract.** Real module names, unexplained-ID refusal, discovery jobs, sandbox preservation and separate build slots are improvements. SwiftPM coverage, target membership and incomplete grouped results remain unsound.

B1–7 remain partial. B8 holds for reported listing failures. The order’s failing-on-k9 evidence is incomplete. Compilation failures against changed APIs establish no behavioural regression.

**Rulings 61–69** — 62 and 65 hold. 61, 63–64 and 66–69 remain incomplete.

**Rulings 43–60** — 45, 47, 50–51, 53 and 59 hold on ordinary paths. 43–44, 46, 48–49, 52, 54–58 and 60 remain incomplete.

**TRIAL-1** — 1 partial (Cargo placement), 2 held, 3 partial (measurement), 4 held, 5 held, 6 held for the demonstrated invocation, 7 held, 8 partial (build reads and incomplete counts), 9 held.

**Second repository — Python no. Swift no.** List one alone disqualifies both, including with fresh scratch state.

Paths below are relative to `crates/`, production files under `src/`.

## List one — ordinary use

- **Must fix** `cjin-procedure/{cases,level,write}.rs` — never mark a full receipt complete while listed undeclared tests were quietly omitted.
- **Must fix** `cjin-procedure/select.rs`, `cjin-store-db/paths.rs` — select changed declared outside build inputs independently of observed reads before renewing receipts.
- **Must fix** `cjin-launch/schedule.rs`, `cjin-procedure/level.rs` — retain every partial failure and attach claims before any retry can stop.
- **Must fix** `cjin-runner-swift/run.rs`, `cjin-runner-pytest/results.rs`, `cjin-execution/execute.rs` — preserve explicit failures across incomplete groups and timeouts.
- **Must fix** `cjin-runner-cargo/{source,harness,artifacts}.rs` — resolve declarations through Ting and group all compiler and linked-product inputs.
- **Must fix** `cjin-execution/execute.rs` — retain genuine runtime reads even when also compiled.
- **Must fix** `cjin-runner-swift/{lib,package}.rs` — resolve products by package identity, expand directory resources, honour individual outside declarations and declared `Package.resolved`.
- **Must fix** `cjin-runner-swift/{manifest,package}.rs`, `cjin/verbs/remaining.rs` — enforce actual source membership, exclusions and local-product dependencies.
- **Must fix** `cjin-procedure/failing.rs` — include top-level Cargo package IDs and restrict repository queries by actual scope.
- **Must fix** `cjin-runner/limits.rs`, `cjin/prove/prove.rs` — remove the one-second floor and install deadlines before root discovery.
- **Should fix** `cjin/verbs/{tests_for,help,init_listed}.rs` — enforce levels, describe actual queries and disclose Swift discovery costs.
- **Should fix** `cjin-discovery/lib.rs`, `cjin-report/lib.rs` — name stranded Python tests across inventory sources and suppress unknown totals.

## List two — rare conditions

- **Must fix** `cjin-runner/bounded.rs`, `cjin-ting-cli/run.rs` — bound pipe joins after the parent exits.
- **Should fix** `cjin-runner-cargo/target_lock.rs` — isolate concurrent build slots so conflicting writers can record disputes.
- **Should fix** `cjin/prove/prove.rs` — refuse failed merge-base resolution when an upstream exists.