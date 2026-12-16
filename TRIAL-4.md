# Trial 4: rebuilt Jin (e28f5dd3) on two Swift packages, dan and ting

All six trial 3 defects are gone, but this build has a new crash that stops dan and ting. I changed no Jin file and the checkout is clean. The machine was heavily loaded for part of the trial (load average up to 39, from another session's build), so some times are inflated.

| Trial 3 defect | Now |
|---|---|
| 8a tail (held receipt ends "0 answered") | **Gone**: `76 tests: 76 answered (76 by receipt)` |
| 1. `prove` builds the nested Swift package | **Gone**: zit ran 76 tests in 52 s with the nested manifests kept |
| 2. One Ting gap blocks all listing | **Gone as a block**: the 3 tests Ting can't place are named and left out. They still can't run (refusal 3) |
| 3. ~45 s per call | **Gone**: 2.5 s with nothing changed |
| 4. Non-test files in `--undeclared` | **Gone** |
| 5. Line-1 rule not stated | **Gone**: `It holds codechi:test on line 2 … move that line to the top.` |
| 6. "size line's to say" with no size line | **Gone** |

## moot-semantics
- **`init`:** 55 s, 6 zones, no merge advised; unchanged by me.
- **`--undeclared`:** 59 files (3 zut, 47 zit, 9 rit); Ting reads all 59.
- **Plans** for a `Stemmer.swift` comment edit, each under 1 s: zut 0 test files, zit 11, rit 20.
- **zut runs:** exit 0 in 0.9 s (no test), then 0.3 s.
- **zit runs:** exit 0 in 52.0 s with 76 ran, then exit 0 in 0.4 s with 76 answered by receipt.

## moot-core
- **`init`:** 83 s, 16 zones, no merge advised.
- **`--undeclared`:** 158 files (59 zut, 51 zit, 48 rit), plus one entry left out "because Jin does not know how a comment is written". The entry is a folder holding `PassageViewsTests.swift`, whose 3 tests Ting can't place.
- **`PassageViews.swift` edit:** zut and zit run nothing (under 1 s). rit runs in 51 s with the 3 tests left out and exits 0.
- **Second edit, `SelectionLayer.swift`, zut `--within 150s`:**

| Call | Exit | Wall | Ran | Answered |
|---|---|---|---|---|
| 1 | 5 | 220 s | 3 | 0 |
| 2 | 4 | 223 s | 0 | 3 |
| 3 (same command) | 4 | 222 s | 0 | 3 |
| No bound | 1 | 337 s | 7 (3 hit the 30 s limit) | 3 |
| Unchanged | 1 | 1.5 s | 0 | 10 |

## dan (plans only)
- **`init`:** 24.8 s. I applied the advised dan+v2 merge exactly as printed, then the 12 paths the next run listed. The third run was clean: bin 51 files, dan 2,740, share 14, 608 in no zone.
- **`--undeclared`:** 110 s, 940 files (277 zut, 584 zit, 79 rit); Ting reads all 940.
- **Default-base plan right after committing:** crash (refusal 1).
- **Workaround:** I replaced the 305 `tests/unit/…` paths with the folder. That plan then selects nothing in 3.1 s.
- **Plans for the `records.py` edit:** zut 10 files (~15 tests) 1.8 s; zit 90 (~468) 2.8 s; rit 112 (~564) 5.3 s.

## ting
- **Move-over:** the Jin 1 move-over steps were clear and correct.
- **`init`:** 473 s. Two merges advised (builder + builder-process, server-core + server-host), which leaves 49 zones.
- **`--undeclared`:** 450 s, 6,916 files (1,807 zut, 2,017 zit, 3,092 rit). Again one folder (`crates/extract/tests/extract/`) is left out for the comment reason.
- **Plans** for an `is_js_whitespace.rs` comment edit: zut 5 files, zit 12, each 2.9 s. rit crashes.
- **Real runs:** exit 0 in 53.2 s with 32 ran, then exit 0 in 2.5 s with 32 answered by receipt. It never exited 5.

## Refusals and wrong behaviour, most serious first
1. **Crash on long lists.** `cjin prove --level zut --plan` on dan, and `cjin prove --level rit --plan` on ting, print `cjin: database error: backend error: Expression tree is too large (maximum depth 1000)` and exit 4. On dan it fails once a zone has more than about 450–500 paths, and `init` itself put 583 single-file paths into zones. The same map worked in trial 3, so this is a regression. On ting no zone has more than 2 paths, so long lists in general seem to trigger it. The message names no fix.
2. **`--within` makes no progress and misreports.** The moot-core calls exit 4 with `Nothing was launched … give a larger --within`, but I saw `swift-test` launched 11 s into the call. Each call runs past the 150 s bound (about 222 s) and records nothing.
3. **Orphaned Swift processes.** Every Swift test stopped at the 30 s limit or at the bound leaves its `swiftpm-testing-helper` running after `cjin` exits (parent process 1). I killed 4 by hand.
4. **Tests Ting can't place can never run.** The run says `Declare their level (cjin init --undeclared prints each line)`, but `--undeclared` gives no line for them. When I declared the file by hand, `prove` refused: `declares level zut, but the runner lists no test in it`, though it holds 3 tests.
5. The split example still separates a library from its own tests, on dan and ting.
6. A plan made right after an edit can refuse until Ting catches up. The message does give the fix (`Run ccting sync`).

## moot-memory
The cause is not a dependency version. `NDArray` and `InferenceFunction` come from Apple's CoreAI framework in the macOS 27.3 SDK. moot-memory's own `FactExtractionKitProviders/CoreAINuExtractFactExtractor.swift` (lines 702–830) uses them with no availability guard, under a macOS 26 minimum.

`Package.resolved` is not committed, and the original's `.build/checkouts` match its pins (moot-core 72fc815, moot-semantics a686fd7, moot-system d395d8e). An exact copy of the original checkout fails both plain `swift build --build-tests` and the pinned-versions build with those 4 errors. Its build products date from 27 June, so they were probably made with an earlier SDK. Because it doesn't build, I didn't run Jin on it.

## What would most stop a newcomer
1. The database crash: dan can't plan zut or zit with the map `init` drew, and ting can't plan rit.
2. On Swift, slow tests make `--within` loop without progress and leave test processes running.
3. Tests Ting can't place have no fix a newcomer can apply.

**Clean-up:** I ran `ccting uninit --force` in all four clones and deleted the clones. I kept `release/cjin`, the `state-*` folders (about 730 MB) and the 9.9 GB ting build in `target-trial/debug`. Notes are in `target-trial/notes-t4/TRIAL-4-notes.md`.
