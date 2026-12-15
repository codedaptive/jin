# k3 review — reject

Reviewed `7f71c211..8f145e7a` on `k1`. Three commits, clean worktree. Source inspection only. Nothing built, tested, started or changed.

**The central fault is that Ting selects tests, but the old read-set machinery still decides whether they need to run.** Jin can certify changed code without testing it.

## Part A

| Fix | Verdict |
|---|---|
| 1. Outside files | Partial. Byte hashing works. Created outputs and some compiler inputs still escape declarations. |
| 2. Stored build inputs | Done. Both paths use `current`. |
| 3. Forget | Partial. Matching registrations judged together, but all groups loaded and obsolete Cargo registrations admitted. |
| 4. Tiers | Done. Derived recursively. Unzoned files have no unit. |
| 5. Unreadable files | Partial. Read errors propagate. `read_link` succeeds on dangling links, which therefore pass. |
| 6. Ting completeness | Done at the adapter. Reasons and stale files retained. |
| 7. Receipts | Partial. Schema and constructor implemented. Publication and subsequent trust are unsound. |
| 8. Declarations | Partial. Root levels removed and test files marked. Cross-zone suites including `cjin-procedure` and `cjin-batch` still declare `zut`. |

## Part B

| Ruling | Verdict |
|---|---|
| 17 | Held. Ting supplies levels. Unknown declared words silently disappear. |
| 18 | Broken. Global refusal includes untouched zones. Earlier-read selection happens after declaration checking. |
| 19 | Partial. Product tests are skipped when discovered. Without another selected file their root may never be listed or reported. |
| 20 | Broken. A selected reader ID expands to every case in its file. Stored reads can override Ting. |
| 21 | Broken by that expansion. An unreached sibling without a result runs. |
| 22 | Broken. Every zone’s receipts are read and outside hashes checked before exclusion. Global declarations can block the run. |
| 23 | Partial. File maps persist. Outside inputs carried as worktree rows are omitted. Obsolete tests and outside paths accumulate. |
| 24 | Broken. Concurrent disagreement can leave a passing receipt. Missing runner coverage can produce an empty pass. |
| 25 | Partial, as A1. |
| 26 | Held. Repository-only membership and count. |
| 27 | Partial. Named stopping reasons refuse correctly. Uncertain selections can still be answered from old reads. |
| 28 | Broken. A matching partial receipt hides never-run tests. `--full --zone` is accepted. |

The ordinary upward walk and failure blocking work. Ruling 8 does not. `passages()` prints explanations but changes neither coverage nor reuse.

## Part C and stack

`prove` is wired. `proven` checks receipts, but neither validates their child references. `--plan` reports selected files before stored-result evaluation. Both supposedly read-only commands create state directories and can replace tool links. Planning can invoke Cargo metadata.

`cjin-plan` is gone. Whole observation and registration APIs are gone. Whole input-history scans remain.

No source parser, independent source graph, direct Ting database access, Wuji reference or human-owner assignment found in production cjin. The Cargo runner still traverses compilation dependencies. Dan and Nagatha remain in acceptance documentation.

## Findings, in priority order

Paths relative to `crates/`.

- **Must fix** `cjin-procedure/src/stored.rs` — invalidate Ting-reached results on covered changes independently of recorded reads. Exclude and report cross-zone reads.
- **Must fix** `cjin-procedure/src/level.rs` — preserve reader IDs through discovery, enforce ruling 8, and refuse unmatched selected files.
- **Must fix** `cjin-procedure/src/{level,proven,write}.rs` — validate child dependencies, refresh evidence before publication and distinguish full coverage from partial receipts.
- **Must fix** `cjin-store-db/src/{observations,receipts}.rs` — atomically invalidate conflicting receipts and their ancestors.
- **Must fix** `cjin-procedure/src/scope.rs` — constrain declaration checks to applicable scope, include recorded readers and reject unknown levels.
- **Must fix** `cjin/src/{context/mod,prove/prove_args}.rs` — eliminate read-only writes and reject zoned full runs.
- **Must fix** `cjin-store-db/src/{paths,links,inputs}.rs` — index readers and fetch only referenced groups and dictionary entries.
- **Must fix** `cjin-evaluator/src/source.rs`, `cjin-runner-cargo/src/build_files.rs` — honor declarations before exclusions.
- **Should fix** `cjin-repo-git/src/file_states.rs` — detect dangling links and decode NUL-delimited Git paths.
- **Should fix** `cjin-acceptance/tests/acceptance/concurrency.rs` — restore dispute assertions through both proof verbs and reinstate deleted CLI coverage.