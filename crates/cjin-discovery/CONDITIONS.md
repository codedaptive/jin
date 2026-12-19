# cjin-discovery

Logic. Source discovery uses the runner and store interfaces.

| Public operation | Condition | Test |
|---|---|---|
| `matching_inventory` | A registration must be nonempty and every row must still match. | `empty_and_stale_inventories_cannot_answer` |
| `discover_all` | Only stale or new roots are built and listed. Subsequent discovery uses the saved inventory. | `relists_only_changed_roots` |
| `discover_listed` | A changed folder listing invalidates a kept failure. The new failure answers while the folder stays unchanged. | `adding_a_file_invalidates_a_failed_listing` |
| `discover_listed` | A missing tool or failure without reads leaves no inventory. The next call lists afresh. | `a_missing_tool_or_failure_without_reads_lists_again` |
| `discover_all` | Repeated and fresh inventories report all ignored names together. | `one_ignored_finding_survives_cached_discovery` |
| `discover_all` | When listing fails, a missing registered input names the test and suggests a fix. | `failed_listing_keeps_its_error_after_the_test_of_a_deleted_file` |
| `discover_all` | A failed listing stops the call but is never saved without tracking information. | `discover_all_reports_a_failed_listing_without_saving_it` |
| `discover_all` | A pending listing leaves even stale names pending while other roots still answer. | `a_fault_leaves_prior_names_pending_and_does_not_block_another_source` |
| `kept_failure` | The stored message answers unchanged only if its reads still match, are tracked and no success answers. | `kept_failure_requires_current_tracked_reads_and_no_answering_success` |
| `discover_all` | A failed listing names a stranded test from the stored listing of a folder enclosing its source too | `cjin-acceptance: selection::deleted_source_names_the_stranded_test::python` |
