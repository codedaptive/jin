# k8 review — reject

Reviewed `679fcd5d..ed8dbb96` on `k1`. Three commits, clean worktree. Source inspection only. Nothing changed, built, tested or started.

**Both Python and Swift can still receive receipts despite missing tests.**

## Part A

| Item | Verdict |
|---|---|
| 1 | Done. Both commands check stored failures independently of rediscovery. |
| 2 | Partial. Global lookups remain. Repository-level pytest collection still includes unrelated siblings. |
| 3 | Partial. Current inventories are checked and the regression restored. One matching inventory can still conceal another stale one. |
| 4 | Partial. Both fixes are printed, but an unrelated unplaced test can refuse a single-zone full run. |
| 5 | Done. Learned programs retry within the invocation. Persistent instability refuses. |
| 6 | Partial. Start time and launch reservations fixed. Discovery and subprocesses can still exceed the bound. |
| 7 | Broken. Two tests sharing 60 seconds can pass with one taking 45 seconds. |
| 8 | Done for normal completion. Infrastructure failure can discard concurrent results. |
| 9 | Partial. Cargo receives jobs and refuses contention. Swift does neither. |

The additional fixes hold for configuration normalization, excluded Cargo locks, both examples and new registration ordering. Namespace discovery and planned counts remain incomplete.

The builder did not demonstrate that each regression fails against k7.

## Swift and rulings

**54 broken.** Both frameworks are implemented, and the fixture covers the requested ordinary cases. The contract suite omits Swift’s shared mixed-verdict check. Swift parses declarations itself, misidentifies extensions, approximates compilation inputs and loses parameterized-test identity. Its build uses the checkout’s `.build` directory regardless of scratch state.

**55–56 partial.** Output syntax works. File classification and placement remain unreliable.

**43, 44, 45, 47 and 53 hold** for their ordinary shared paths. **46, 48–52 remain incomplete** as detailed below.

**Second repository — Python no. Swift no.** List one alone disqualifies both.

## List one — ordinary use

Paths relative to `crates/`, production files under `src/`.

- **Must fix** `cjin-procedure/cases.rs:40–45,201–218` — collect changed/reached undeclared files independently of other picks. Currently a lone unzoned undeclared test at rit can escape discovery and receive a receipt.
- **Must fix** `cjin-procedure/{scope,cases,prove,proven}.rs` — scope failure queries, placement refusals and pytest collection before discovery. Collect exact repository-level files.
- **Must fix** `cjin-procedure/{spare,size}.rs` — require complete current inventory coverage across applicable sources and apply identical uncertain-selection rules during planning.
- **Must fix** `cjin-execution/execute.rs:46` — enforce individual deadlines and record each timeout against its test.
- **Must fix** `cjin-runner/limits.rs`, `cjin-ting-cli/run.rs`, `cjin-runner-cargo/{run_command,list_doctests}.rs` — enforce one absolute invocation deadline throughout discovery and preparation.
- **Must fix** `cjin-runner-swift/{names,lib}.rs` — obtain actual method locations and module identities. Reject incomplete listings instead of silently filtering unmatched IDs.
- **Must fix** `cjin-runner-swift/{package,lib}.rs`, `cjin-rows/settled.rs` — record verified compilation inputs, respect source exclusions and local dependencies, exclude `Package.resolved` unless declared outside.
- **Must fix** `cjin-runner-swift/{results,run}.rs` — preserve parameter rows, reject unexpected results, reconcile Linux XCTest IDs and isolate diagnostics. Add `grouped::check_group`.
- **Must fix** `cjin/verbs/init.rs`, `cjin-zonemap/beside.rs` — use runner inventories, measure individual files, discard impossible dependencies and preserve existing zones.
- **Should fix** `cjin-runner-pytest/packages.rs`, `cjin/verbs/remaining.rs` — recognize nested namespace layouts and validate Swift placement against actual target paths.

## List two — rare conditions

- **Must fix** `cjin-runner-swift/{lib,run}.rs` — isolate build directories, propagate jobs and verify built inputs remain unchanged through execution.
- **Must fix** `cjin-launch/schedule.rs:96–103` — stop new launches on fatal publication failure but drain and save completed workers.
- **Should fix** `cjin-store-db/registrations.rs` — handle pre-upgrade timestamp ties conservatively.