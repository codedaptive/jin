# Trial 2: rebuilt Jin (75b0704e) on dan, moot-memory and ting

The trial did not go fully as briefed. On ting, `cjin init --undeclared` was still running at 10 minutes, so I stopped it, and ting's tests were never declared. moot-memory does not compile here, so it got only the plan steps. I changed no Jin file.

| Trial 1 defect | Now |
|---|---|
| 1. `--undeclared` lists non-tests; the refusal names the wrong fix | **Gone** on dan: all 940 lines are `test_*.py`, and the 92 helper files were left out. The refusal now ends `…remove the declaration line (codechi:test zut) if this file is a helper…`. Not checked on ting (stall). |
| 2. `--within` can't start a first run | **Gone**: the first file started at 82.9 s and the call exited 0. |
| 3. Poor zone advice | **Partly fixed.** It advises a merge only when two zones use each other both ways, gives sizes, warns when a zone passes a third of the repo, and now proposes zit. It still gives no real split advice: its split example cuts `lib/dan` from its own tests. dan ends with 80% of its files in one zone. |
| 4. `init` and `prove` disagree on roots | **Gone**: `roots = ["crates"]` worked in both. |
| 5. Clones inside the build folder break the build check | **Not retested**: the clones moved out. In the new layout the build check passed. |
| 6. No `levels`, no refusal | **Gone**: `…lists no levels. Add this line at its top…`, exit 3. |
| 7. `init` rewrites zones on reruns | **Gone** for the file. One small leftover: dan's first rerun advised 2 paths that the first run had called "uses no zone's code". |
| 8a. "0 tests" in plans | **Gone**: plans say "not yet known". A run answered by a stored receipt still ends `0 tests: 0 answered`, though the receipt covers 124. |
| 8b. Waste warning for zones not run | **Gone**. |
| 8c. 50 "declared zut but reads…" lines | **Gone**. |
| 8d. `--help` | **Gone**: every verb answers it. |
| 9. Jin 1 config | **Gone**: the refusal gives 4 move-over steps. |

## dan (Python)
- **Zone map:** `init` took 30 s and drafted 4 zones (bin, dan, share, v2). It advised merging dan and v2, with the over-a-third warning; I followed it. Reruns then advised adding 2 test paths, then 10 more; I added them. Final map: bin 51 files, dan 2,740, share 14, and 608 in no zone (3,413 files in all).
- **Undeclared:** 940 files in 143 s: 277 zut, 584 zit, 79 rit. I applied, committed and re-indexed; Ting reads exactly those counts.
- **Plans** for the comment edit in `records.py`, with `--base HEAD`, counts from my own text search:

| Level | Time | Test files | Test functions |
|---|---|---|---|
| zut | 1.6 s | 10, plus 5 reached files with no declaration | about 15 |
| zit | 1.5 s | 90 | about 468 |
| rit | 3.2 s | 93, plus 3 repo-level | about 530 |

  Trial 1 had 95 files at zut for the same edit, and the old Jin reopened about 2,100 tests.

## moot-memory (Swift)
Swift dependencies resolved from the local cache; Cargo's git dependencies did not resolve offline. The package itself does not compile here: `error: 'NDArray' is only available in macOS 27.0 or newer`. So there are no test listings and no undeclared count. The comment edit in `DrawerStateValidator.swift` planned in 0.4–0.7 s, listing only that file, count "not yet known".

## ting (Rust)
- **Zone map:** after I followed the Jin 1 move-over steps, `init` took 51 s and drafted 51 zones. It advised two merges (server-core+server-host, 752 files; builder+builder-process, 675 files). After them: 49 zones, no further advice, and reruns gave identical output.
- **Undeclared:** stopped at 600 s with no output (finding 1).
- **Plans** for the trial 1 edit in `is_js_whitespace.rs`: zut 4.4 s, zit 5.0 s, rit 6.8 s. Each listed 20 files in zone search, all without declarations; zit and rit added nothing.
- **Real runs** (it never exited 5, so there was nothing to repeat):

| Call | Exit | Wall | Ran | Answered |
|---|---|---|---|---|
| 1, `--within 150s` | 0 | 96.4 s | 124 | 0 |
| 2, unchanged | 0 | 3.1 s | 0 | 124 by receipt |

## Refusals and wrong behaviour, most serious first
1. **ting `cjin init --undeclared` took over 10 minutes:** `cjin init: still counting the files of its own zone each of 6826 test files uses (584 s so far; Ting has answered 53 questions)`. Ting answered only 4 questions in the last 480 s. Ruling 70 promises minutes. Another session was running Jin's own tests at the same time, which may have slowed Ting.
2. **ting's test files with no declaration run anyway, and the fix it gives is wrong.** `cjin prove --level zut --within 150s` printed `crates/search/src/search/is_js_whitespace_tests.rs holds 2 tests inside product code … Fix: move the test bodies to a sibling test file that declares its level`. That file already is the `#[cfg(test)] mod` sibling file; only the declaration is missing. Ruling 18 says such a file never runs.
3. **The default base counts the declaration commit as the change.** dan's zut plan without `--base` selected all 277 zut files, each marked `(reached from the change, new or changed test file)`.
4. **moot-memory with no `jin.toml`:** `cjin init` refuses and prints a Cargo template with `roots = ["crates"]`, a folder this repo doesn't have, and no Swift runner. Ruling 71 says `init` writes the runners it detects. Following the template gives `the cargo root "crates" holds no Cargo package … such as roots = ["crates"]`.
5. **A refused `init` still writes its zones.** After the failed Swift build it exited 3 but had written 9 zones covering `Sources/` only. Because `init` never changes an existing map, the `Tests/` folders will not be placed once the build is fixed.
6. **moot-memory's rit plan says `repo rit: no test; the change reaches none at this level`.** Ting does reach `LocusKitTests/StateTransitionTests.swift`.
7. **Smaller wording problems:**
   - The `init` report says "tests counts those that declare a zone level" while counting undeclared files.
   - It prints "a Cargo package's test targets are built" while building Swift.
   - The waste warning `124 tests in crates/search rerun when any of its 336 files changes` overstates: those 124 were selected by reach.
8. **A refusal that worked well:** a plan run one second after an edit refused with `Ting's answer cannot be used (stale…). Run ccting sync …`, and the fix worked.

## What would most stop a newcomer
1. On a big repository, `init --undeclared` never finishes, so there is no way to get the declaration lines.
2. Committing the declarations, as advised, makes the next default `prove` select every declared test.
3. On a Swift or mixed repository the first steps are wrong: the template doesn't fit the repo, there's no Swift help, and a failed `init` leaves a half-drafted map that later reruns won't fix.

**Clean-up:** I ran `ccting uninit --force` in each clone and deleted the clones. I kept `release/cjin` and the `state-*` folders (`state-moot` holds 585 MB of Swift build output). The older `debug/` and `target-trial/ting` from earlier attempts are untouched.

Notes and raw outputs are in `~/devlop/jin-trial/target-trial/notes-t2`; open `TRIAL-2-notes.md` first.
