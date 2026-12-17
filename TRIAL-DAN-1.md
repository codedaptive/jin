The trial ran to the end. Across 26 `prove` calls on Dan, **no test failed or errored, and the only refusals were two "Ting index stale" ones.** The serious problem is speed: Jin runs each test in its own pytest process, so it is 10 to 100 times slower than running pytest directly.

The machine was busy throughout (load average 25 to 35 from other sessions, including another agent running its own `cjin` from `~/devlop/jin-s1`), so the absolute times are inflated.

**Setup.** `cjin init` took 15.8 s and advised merging dan with v2. Applied as printed, the merged zone holds 2,729 of 3,413 files, and init warned about that. The second run advised 12 more paths for dan; the third run was clean. `--undeclared` gave 940 lines (277 zut, 584 zit, 79 rit), all applied; a rerun listed none. Committed, then `ccting index .`.

## Runs
Each call is written as exit code / wall time / tests that ran. "ans." means answered by an earlier stored result or receipt.

| Edit | Level | Plan | Calls | Repeat call |
|---|---|---|---|---|
| landing/shared/records.py | zut | 3 / 0.4 s (stale), then 0 / 1.4 s | 0 / 43.6 s / 49 | 0 / 1.2 s / 49 ans. |
| records.py | zit | 0 / 2.2 s | six calls, all exit 5 at about 150 s: 141, 192, 152, 56, 58, 101 | 5 / 150.6 s / 55 ran; 749 ans., **308 never reached** |
| model/clock.py (bottom) | zut | 3 (stale), then 0 / 2.7 s | 5 / 150.2 s / 139; 0 / 31.9 s / 25 | 0 / 1.9 s / 109 ans. |
| zone/ccjin_exit.py (middle) | zut | 0 / 3.4 s | 0 / 65.8 s / 71 | 0 / 1.9 s / 109 ans. |
| zone/ccjin_exit.py | zit | 0 / 1.6 s | four exit-5 calls at about 150 s: 108, 136, 132, 109; then 0 / 41.9 s / 25 | 0 / 1.3 s / 619 ans. |
| scheduler/last_epoch.py (middle) | zut | 0 / 1.5 s | 0 / 8.0 s / 7 | 0 / 1.3 s |
| program/mail.py (top) | zut | 0 / 1.8 s | 0 / 17.3 s / 9 | 0 / 4.6 s |

Failed: 0. Errors: 0. No pytest process was left running after any call.

**Memory:** peak RSS was 98 MB including the pytest children (`time -l`); `cjin` alone was 82 MB. **State folder:** 109 MB at the end.

## Failures and refusals
- **Fails without Jin too:** 0.
- **Fails only under Jin:** 0. Outside Jin, using Dan's own recipe (`python3.15 -m pytest -p no:cacheprovider -o 'pythonpath=lib v2 v2/tools scripts'`):
  - records.py zut set: 49 passed in 4.5 s.
  - ccjin_exit.py zit set: 510 passed in 6.6 s.
  - The full records.py zit selection: 1,063 passed in 8.1 s, including the 308 Jin never reached.
- **Refused by Jin:** 2, both the same: `Ting's answer cannot be used (stale: N files pending …). Run ccting sync …`. Each came when the plan ran within a second of an edit. `ccting sync` then said "Already up to date", so this was a race with Ting's file watcher. The named fix works, but an agent that edits and then proves will hit this every time.
- **Selection check:** grep finds 7 test files that import an edited module directly, all declared zit. Jin ran all 7. Ting lists Dan's `dan.*` imports as "unresolved", but that cost nothing here.

## What a Dan coder would have to change
- Commit the zone map and the 940 declaration lines (both scriptable from init's output).
- Separate dan and v2 so they stop using each other, and move v2's 206 tests that use dan to rit; otherwise one zone holds 80% of the repository.
- Wait for Ting, or run `ccting sync`, between an edit and `prove`.
- Expect to repeat zit calls many times, and accept that edit-then-revert reruns tests: reverting clock.py made 71 tests run again under the next edit.

## What would stop Dan from switching, most serious first
1. **Speed.** About 10 times slower at zut and about 100 times at zit. One zit proof of a one-line edit needs about ten 150-second calls, against 8 s of plain pytest. That works against Jin's own purpose of making reruns unnecessary.
2. **Zone size.** The merge init advises makes one zone of 2,729 files, so a one-line edit selects 600 to 1,100 zit tests.
3. **Time before the first test.** Each call spent 6 to 78 s before launching its first test (the most under load), out of a 150 s bound.
4. **The stale-index race** right after every edit.
5. **Confusing output.** The total can shrink between calls when tests reached through uncertain edges are spared (164 became 109). Also, a test declared zut (`test_land_history.py`) reads zone bin.

Cleanup: Ting was removed from the clone and the clone deleted. `target-trial/debug` was already gone when I came to delete it; I didn't remove it. Jin's tree is unchanged. Everything is in `target-trial/notes-dan1/`; `summary.tsv` has the per-call table, `outside-*.txt` the direct pytest runs, `state-dan` is kept.
