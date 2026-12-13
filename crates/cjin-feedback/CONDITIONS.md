# cjin-feedback

Pure logic. The caller supplies the folders containing manifests.

| Public operation | Condition | Test |
|---|---|---|
| `tests_per_package` | Counts Cargo cases by package and ignores pytest. | `counts_only_cargo_cases` |
| `feedback` | More than 20 distinct existing Rust sources in the nearest package trigger broad feedback. Recommendations can be disabled. | `broad_uses_nearest_package_and_distinct_existing_sources` |
| `feedback` | More than five seconds and more than 200 pytest worktree reads produce separate findings. | `slow_and_wide_thresholds` |
| `feedback` | A package with one source becomes broad at 51 cases. | `more_than_fifty_cases_make_a_small_package_broad` |
