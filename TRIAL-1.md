I ran the whole trial on both repositories, but two things stopped it from going as briefed. The ting real run never ran a test with `--within 150s`. And `init --undeclared` tells you to declare files that hold no tests, which later blocks `prove`. No Jin file was changed.

## ting (Rust, 51 crates)
- **Zone map:** `init` drew one zone per crate (51), with an 11,084-line report. I made the merges it advised (builder+builder-process, extract+extract-preparse, server-core+server-host, index+repo-state, then +watcher on the second pass), leaving 46 zones. All four first pairs only use each other through test-only dependencies, which `init` does not say.
- **Undeclared:** 7,807 files: 4,071 zut, 3,736 rit, 0 zit. I applied the 7,497 `.rs` lines and committed; `ccting tests --json` shows 3,763 zut and 3,732 rit declared.
- **Edit:** a comment line in `crates/search/src/search/is_js_whitespace.rs`.
- **Plans:** zut, 2.6 s: 12 test files, all in zone search. zit, 2.5 s: none. rit, 6.7 s: 1,151 test files across about 20 crates.
- **Real runs:**

| Call | Exit | Wall | Ran | Answered |
|---|---|---|---|---|
| 1, `--within 150s` | 4 | 131 s | 0 (50 remaining) | 0 |
| 2, unchanged | 4 | 3 s | 0 (50 remaining) | 0 |

  It never exited 5, so there was nothing to repeat. As an extra, one run without `--within` took 13 s and 50 of 50 passed. Two more `--within 150s` calls then exited 0 in 2–3 s, answering from the receipt with nothing rerun.

## dan (Python)
- **Zone map:** `init` drew 6 zones and put 810 `tests/` files into them. I added `levels` and made the advised merges over two passes, ending at 3 zones: bin, status_counts, and codeteam2, which holds all of `lib/dan` and `v2` (about 2,750 files).
- **Undeclared:** 1,032 files: 969 zut, 63 rit, 0 zit. I applied all of them; Ting reads all 1,032 as declared.
- **Plans for `records.py`:** zut, 0.9 s: 95 test files (about 468 test functions by a text count), all in codeteam2. zit, 0.7 s: none added. rit, 1.6 s: 6 more repo-level files, 101 in total. The old Jin reopened about 2,100 tests for the same edit. `--plan` created no state folder, as intended.

## Refusals and wrong behaviour, most serious first
1. **`init --undeclared` lists files that are not tests.** In ting, 310 are fixtures (`.json`, `.nix`, `.vue`, `.py`…), given `//` lines that would corrupt a `.json` or `.nix` fixture; I skipped those. Another 627 are `.rs` helpers with no tests. In dan, 73 are fakes, helpers, `__init__.py` and `conftest.py`. After I edited one declared helper, `cjin prove --level zut` exited 3 with `crates/cli-support/src/test_out.rs declares level zut, but the runner lists no test in it … Give it a test the runner lists, or delete the file.` The real fix is to remove the line `init` proposed, and the message never says so.
2. **`--within` can't start a first run.** `--within 150 s left no time to launch a test … the first test file needs up to 1501 s` (50 tests × the 30 s limit). It exits 4, so you can never repeat your way through. The message does say how to fix it: "give a larger --within, or none."
3. **`init` gives poor zone advice.** It never proposes zit and only ever advises merges, never splits. In ting about half the tests become rit, so a comment edit reaches 1,151 files at rit. In dan the merges leave one zone holding nearly the whole product.
4. **`init` and `prove` disagree on roots.** `init` accepted `roots = ["crates"]`; `prove` then refused with `cjin: crates: no package of the workspace has its manifest there`, naming no fix.
5. **The briefed layout breaks the build check.** The clones sit inside `CARGO_TARGET_DIR`, and after 133 s `prove` exited 4 with `… .rlib reads target files Cargo did not attribute: {"stat …/target-trial/ting" …`, naming no fix. For ting runs only, I pointed `CARGO_TARGET_DIR` at the sibling folder `target-trial/cargo-ting`.
6. **No `levels` gives no refusal.** `init` on dan's file printed `(codechi:test )` with an empty level.
7. **`init` rewrites zones on reruns.** Its step 5 says a rerun "changes nothing", but reruns added 18 and then 2 more test paths.
8. **Misleading output:**
   - Plans head and end with "0 tests" while listing 12 or 95 files.
   - After a run that only touched search, it printed "inefficient tests detected" for `crates/shared` and `crates/store`.
   - It printed 50 lines like "declared zut but reads crates/fts-tokens/Cargo.toml and 1170 more files".
   - `cjin --help` omits `--within` and `--jobs`, and each verb refuses `--help`.
9. **Jin 1 config.** The refusal says `jin.toml is in Jin 1's form ([[check]]). Jin 2.0 reads [[runner]] tables` but not how to move over. With the file gone, the template it printed was good.

**Clean-up:** `ccting uninit` asked for confirmation and cancelled itself; I had already chained the delete, so the clones went without it. Its only job is deleting `.ccting/` inside each clone, and no ccting process was left. Ting's global builder log and queue still mention the paths. I also deleted the ting build outputs (`target-trial/debug`, `target-trial/cargo-ting`). Kept: `release/cjin`, `state-ting` and the notes.

## What would most stop a newcomer
1. Following the `--undeclared` lines exactly as given corrupts fixtures and declares helpers, and the later refusal points at the wrong fix.
2. `--within` cannot get a fresh repository started.
3. Advice that only merges gives oversized zones and big rit reruns.

Files are in `~/devlop/jin-trial/target-trial/notes`:
- `TRIAL-1-notes.md`
- `ting-*.txt`, `dan-*.txt`
