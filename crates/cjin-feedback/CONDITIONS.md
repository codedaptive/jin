# cjin-feedback

Pure logic. The caller supplies the folders containing manifests.

| Public operation | Condition | Test |
|---|---|---|
| `tests_per_package` | Counts Cargo cases by package and ignores pytest. | `counts_only_cargo_cases` |
| `feedback` | More than 20 distinct existing Rust sources in the nearest package trigger broad feedback. Recommendations can be disabled. | `broad_uses_nearest_package_and_distinct_existing_sources` |
| `feedback` | More than five seconds and more than 200 pytest worktree reads produce separate findings. | `slow_and_wide_thresholds` |
| `feedback` | A package with one source becomes broad at 51 cases. | `more_than_fifty_cases_make_a_small_package_broad` |
| `feedback` | Ruling 68: a broad crate is named only as the package of a test selected in this run | `r68_broad_feedback_names_only_the_package_a_selected_test_belongs_to` |
| `feedback` | Broad-crate feedback says why the tests were selected, never a count of edited files | `broad_feedback_says_why_the_tests_were_selected` |
