# cjin-discovery

Logic. Source discovery uses the runner and store interfaces.

| Public operation | Condition | Test |
|---|---|---|
| `matching_inventory` | A registration must be nonempty and every row must still match. | `empty_and_stale_inventories_cannot_answer` |
| `discover_all` | Only stale or new roots are built and listed. Subsequent discovery uses the saved inventory. | `relists_only_changed_roots` |
| `discover_all` | Repeated and fresh inventories report all ignored names together. | `one_ignored_finding_survives_cached_discovery` |
| `discover_all` | When listing fails, a missing registered input names the test and suggests a fix. | `failed_listing_names_the_test_of_a_deleted_file` |
| `discover_all` | A failed listing names a stranded test from the stored listing of a folder enclosing its source too | `cjin-acceptance: selection::deleted_source_names_the_stranded_test::python` |
