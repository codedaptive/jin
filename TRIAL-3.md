# Trial 3: rebuilt Jin (c8a30040) on dan, a Swift package and ting

Most of trial 2's defects are gone. Two new problems are serious: moot-core's Swift tests can't be set up at all, and moot-semantics' Swift tests don't run as the repository is laid out. I changed no Jin file; the Jin checkout is clean.

| Trial 2 defect | Now |
|---|---|
| 1. ting `init --undeclared` > 10 min | **Gone**: it finished in 461 s and printed progress throughout. |
| 2. Undeclared `*_tests.rs` run, wrong fix | **Gone**: exit 3 with `…is_js_whitespace_tests.rs declares no level. Add this line at its top: // codechi:test <level>…`. `--plan` still says "would run" for it and exits 0. |
| 3. Default base counts the declaration commit | **Gone**: it selects nothing on all three repos. On ting this costs 44.6 s (new finding 3). |
| 4. No `jin.toml`: wrong template | **Gone**: `init` wrote a Cargo and a Swift runner. |
| 5. Refused `init` writes zones | **Gone**: the refused moot-core `init` wrote nothing. |
| 6. rit plan says "no test" though Ting reaches one | **Gone**: the rit plan lists 9 rit files. |
| 7. Wording | **Gone**: the Swift build is described correctly, the counts are accurate, and the waste line is now true (an unrelated edit in `crates/search` does pick all 32 again). |
| 8a tail. A held receipt ends `0 tests: 0 answered` | **Still there**: `held … (76 tests)` is followed by `0 tests: 0 answered, 0 ran`. |

## dan (Python)
- **`init`:** 15.0 s (trial 2: 30 s). It drafted bin, dan, share and v2 and advised merging dan and v2 (with the over-a-third warning). The rerun advised 12 more test paths; the third run was clean. Final map: bin 51 files, dan 2,740, share 14, and 608 in no zone. Its split example still cuts `lib/dan` from its own tests.
- **`--undeclared`:** 28.7 s (trial 2: 143 s). 940 files: 277 zut, 584 zit, 79 rit, all `test_*.py`. Ting reads exactly those counts.
- **Default-base plan right after the commit:** nothing selected, 6.8 s.
- **Plans for the `records.py` comment edit:**

| Level | Time | Test files | Test functions (text count) |
|---|---|---|---|
| zut | 6.7 s | 10 | ~15 |
| zit | 6.8 s | 90 | ~468 |
| rit | 7.7 s | 93 | ~530 |

  The same zut plan takes 2.5 s with `--base HEAD`.

## Swift
- **moot-core** builds (37 s), but `cjin init` exits 3 after 92 s: `ContextDistillLibTests.PassageViewsTests/explicitOversizedFirstGroupAndNoSkipping(): Ting places no declaration of it … Run ccting sync, then list again.` Ting indexes those 3 `@Test` functions as free functions, without their struct. Syncing doesn't help, and because the Swift root is the whole package, there is no workaround. So I used **moot-semantics** (builds in 21 s).
- **`init`:** 56.6 s. It wrote the runners and 6 zones (the Swift and Rust halves of 3 libraries) and advised no merge; the rerun was identical. `--undeclared`: 9.2 s, 59 files (3 zut, 47 zit, 9 rit).
- **Plans** for a comment edit in `Stemmer.swift`, each under 1.2 s: zut 0 files, zit 11, rit 20.
- **zut real runs:** exit 0 in 1.6 s (no test reached, receipt written), then exit 0 in 0.8 s.
- **Extra zit run:** exit 3, `error: the package at '…/packages/libs/MootProductIdentity' cannot be accessed`.

## ting (Rust)
- **Move-over:** the Jin 1 steps were clear and worked.
- **`init`:** 369 s, almost all of it a cold build of the test targets. It drew 51 zones and advised the same two merges as trial 2, leaving 49.
- **`--undeclared`:** 6,836 files: 1,807 zut, 1,966 zit, 3,063 rit (45% rit). Three are not tests: `tool-symbol/…/answer_symbol.rs`, `answer_symbols_in.rs` and `tessera/tests/tools/search_index.rs`.
- **Plans** for `is_js_whitespace.rs`: zut 5 test files, zit +7, rit +1,038.

| Call | Exit | Wall | Ran | Answered |
|---|---|---|---|---|
| 1, `--within 150s` | 0 | 98.3 s | 32 | 0 |
| 2, unchanged | 0 | 44.4 s | 0 | 32 by receipt |

It never exited 5, so there was nothing to repeat.

## Refusals and wrong behaviour, most serious first
1. **`prove` and `init` build different Swift packages.** `init` lists tests through the root `Package.swift`. `prove` builds the nearest one (`cjin-runner-swift/src/lib.rs:98`), here `packages/libs/LatticeLib/Package.swift`, which doesn't build in this repo, and exits 3. As a diagnostic I deleted the nested manifests in the clone: the run then passed 76 tests in 51.4 s, and 0.8 s unchanged.
2. **One gap in Ting's index blocks every listing** (moot-core above). The fix the message gives, `ccting sync`, doesn't work.
3. **The ruling-75 check costs one `git cat-file` per declared file on every call.** Every ting plan or run with the default base pays about 45 s, even when nothing changed (2.7 s with `--base HEAD`). Of real run 1's 98 s, about 45 s was this.
4. **`--undeclared` lists 3 files that aren't tests** on ting.
5. **The declaration must be on line 1**, and neither `init` nor its `--help` says so. My apply script put 32 lines after `#![cfg(unix)]`, and Ting ignored them until I moved them to the top.
6. **Plans end** `…how many tests would run is the size line's to say`, even when no size line was printed.

## What would most stop a newcomer
1. Swift repositories with nested `Package.swift` files can't run tests through `prove`, and one Ting indexing gap blocks `init` for a whole package.
2. On a large repository, every call pays about 45 s until the declarations reach the upstream branch.
3. Advice to declare cross-crate tests as rit puts 45% of ting's tests at rit, so one comment edit reaches 1,038 rit files.

**Clean-up:** I ran `ccting uninit --force` in all four clones and deleted them. I kept `release/cjin`, the `state-*` folders (moot 690 MB) and the 9.9 GB ting build in `target-trial/debug`. Say if you want those removed.

Notes and raw outputs are in `~/devlop/jin-trial/target-trial/notes-t3`; open `TRIAL-3-notes.md` first.
