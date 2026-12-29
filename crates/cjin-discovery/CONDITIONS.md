# cjin-discovery

Logic. Source discovery uses the runner and store interfaces.

| Public operation | Condition | Test |
|---|---|---|
| `matching_inventory`, `newest_failed_inventory` | A registration must be nonempty and every row must still match. The failure with the newest matching note for this source wins. Without such a note, the first matching failure wins. Only if no failure matches does the first matching pass answer. | `empty_and_stale_inventories_cannot_answer`, `newest_failing_inventory_wins_over_key_order`, `only_matching_failures_with_a_local_note_outrank_the_first_unnoted_failure` |
| `discover_all` | Only stale or new roots are built and listed. Subsequent discovery uses the saved inventory. | `relists_only_changed_roots` |
| `discover_all` | Repeated and fresh inventories report all ignored names together. | `one_ignored_finding_survives_cached_discovery` |
| `discover_all` | When listing fails, a missing registered input names the test and suggests a fix. | `failed_listing_names_the_test_of_a_deleted_file` |
| `discover_all` | A failed listing names a stranded test from the stored listing of a folder enclosing its source too | `cjin-acceptance: selection::deleted_source_names_the_stranded_test::python` |
| `stranded_lines` | For an uncollected file or a failed per-file or per-folder listing (a build error in `refuse_fatal` or a pending listing in `refuse_listing`), the gone-file look reads the kept listings from the path's deepest configured root through every folder down to the path itself. It returns each line once for every test those listings record as reading a gone file, wherever the test's own file lies. Only `strand_uncollected` keeps just the tests whose own files lie at or under the uncollected file's path. | `stranded_lines_rows`, `refuse_fatal_rows`, `refuse_listing_rows`, `strand_uncollected_distinct_file_chains` |
