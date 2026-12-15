# Dan at 5369a2f61

Both recordings covered 996 cases from the same 83 files on the same commit, using 12 requested workers. All 996 passed in both, with 996 answers and no launches on the following proof. Both stores passed integrity checks.

| Measurement | 2.0.8 per case | jS per file |
|---|---:|---:|
| Elapsed seconds | 1,179 | 336 |
| Database bytes | 7,303,168 | 6,701,056 |
| Distinct direct sets | 126 | 83 |
| External row occurrences | 318,340 | 8,321 |
| Selected cases across 200 commits | 7,599 | 8,238 |
| Mean selected per commit | 37.995 | 41.190 |
| Per-case selections missing from jS | | 0 |

Both times include discovery and execution. The grouped run finished its first 713 cases in 327 seconds and its last 283 in a further 9 seconds. The baseline recorded in four batches. Host load varied substantially between runs, so these are observed times, not a controlled speed comparison. An earlier empty-store jS trial took 890 seconds at higher load. It produced exactly the same historical selections. The final run additionally folds Homebrew-linked package files into the environment fingerprint.

Every old repository content and listing edge was present. For 67 cases the old probes on `lib/dan` and `lib/dan/paths` became directory listings. These still distinguish an absent directory and also register changes to its members. The two lines labelled lost stat paths in the raw output count only exact row types. See `probes.txt`.

Use `dan-commits.tsv` for the per-commit counts. The `initial` directory preserves a development run that needed to relist because the fingerprint changed and ran individual retries under load. Its timing and partially isolated results are excluded from the table.
