# k7 review — reject

Reviewed `55edd449..f4d40e2f` on `k1`. Three commits, clean worktree. Source inspection only. Nothing changed, built, tested or started.

**A Python repository can still receive a complete receipt without running its tests. A stored failure can still disappear.**

## Part A

| Item | Verdict |
|---|---|
| 1 | Partial. `prove` checks omitted failures, but `proven` still trusts the partial receipt. |
| 2 | Partial. Pytest roots `.` and trailing slashes are fixed. Zone validation precedes normalization. |
| 3 | Partial. Narrower pytest collection works for zones. Repository-level collection, global declaration and failure lookups, and uncertain selection remain problematic. |
| 4 | Done. Empty-file checks respect node and level. |
| 5 | Partial. Sparse existence works. An excluded lock file previously absent can still invalidate a result when created. |
| 6 | Done, subject to the newest-registration tie below. |
| 7 | Partial. Sibling Python packages are found. Namespace packages are missed, and sibling tests remain unzoned. |
| 8 | Partial. Every connecting file and `git add` are present. The merge example disappears with fewer than two zones. |

Both requested list-two fixes are present. Parent links are checked and configuration replacement uses rename.

## Rulings

- **47 broken.** Caps are gone. Both reported unbounded runs nevertheless stopped after 176 tests, leaving ten for another invocation.
- **48 broken.** `--plan` counts historical listings and already answered tests. A fresh full plan can miss embedded tests entirely.
- **49 broken.** Estimated durations cannot guarantee completion within the bound. Discovery and builds can exhaust it. Startup timing is recorded before preparation. Ordinary failure precedence works.
- **50 broken.** Worker count works, but Cargo preparation receives `1` regardless of `--jobs`. Jin still waits for other Jin processes.
- **51 broken.** Parallel results wait for earlier files before saving. The kill test is serial.
- **52 broken.** Thirty seconds applies to a file process. A timed-out pytest case can become a tracer refusal instead of a stored slow-test error. Separate build limit holds.
- **53 held.**
- **43 broken.** `proven` bypasses the new failure check. A matching failure absent from rediscovery also drops out.
- **44 held** for configured zones and ordinary paths.
- **45 held.**
- **46 broken.** The builder’s own Python fixture drafts `src/shop` alone, leaving `tests/test_cart.py` declared `zut` outside every zone. Nothing explains how to repair that placement.

## Second repository

**No.** List one alone disqualifies it. Scratch state cannot correct missing tests or false certification.

## List one — ordinary use

Paths relative to `crates/`, production files under `src/`.

- **Must fix** `cjin-procedure/{proven,prove,cases}.rs` — enforce matching nonpasses independently of rediscovery before accepting receipts.
- **Must fix** `cjin-procedure/{scope,cases}.rs` — constrain lookups and collection before discovery, including repository-level selections.
- **Must fix** `cjin-procedure/spare.rs` — require a current inventory before sparing a file. Restore the same-file fresh-case regression changed in `tests/soundness.rs`.
- **Must fix** `cjin-procedure/{scope,write}.rs` — refuse unresolved zone-test placement before certifying completeness.
- **Must fix** `cjin-launch/outcome.rs` — retry learned programs within the invocation.
- **Must fix** `cjin-launch/files.rs`, `cjin/prove/bound.rs` — reserve sufficient execution and saving time, measure actual launches.
- **Must fix** `cjin-execution/execute.rs` — enforce per-test deadlines and preserve timeout errors.
- **Should fix** `cjin-procedure/size.rs` — count current, unanswered cases only.
- **Should fix** `cjin-runner-pytest/packages.rs`, `cjin-zonemap/{draft,examples,report}.rs` — include namespace packages, explain unzoned tests and always show both examples.
- **Should fix** `cjin-config/lib.rs`, `cjin-procedure/claimed.rs` — normalize before validation and preserve excluded absent hashes.

## List two — rare conditions

- **Must fix** `cjin-launch/schedule.rs` — persist in completion order so interruption loses no finished file.
- **Must fix** `cjin/runners.rs`, `cjin-runner-cargo/target_lock.rs` — propagate jobs and isolate concurrent builds without waiting.
- **Should fix** `cjin-store-db/registrations.rs` — order registrations by transaction sequence, replacing the test’s timing sleep.