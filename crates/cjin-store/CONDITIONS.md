# cjin-store

Interface. The shared suite in `cjin-store-contract/tests/` covers `cjin-store-db`, `store-memory`.

| Public operation | Condition | Test |
|---|---|---|
| `Receipts::save_receipt, receipt, receipt_for, latest_receipt` | Saves are idempotent. Exact node, level and code select the newest receipt; node and level alone the newest saved. Each file's hash and each declared outside hash survive. | `receipts_keep_the_newest_exact_match_with_their_file_and_outside_hashes` |
| `Observations::observations_of, RegistrationIndex::registrations_of` | Only named tests contribute history, keys and durations. | `history_is_scoped_to_named_tests` |
| `Store::save_run, observations_of` | Concurrent writers append distinct IDs and leave one registration. | `concurrent_observations_survive` |
| `Store::forget_test` | Hides only observations of selected keys and keeps registrations. | `forget_only_selected_keys` |
| `Store::registrations_of, rows_of` | Duration, keys and input rows survive a save. | `registration_and_reverse_index` |
| `Store::all_groups, tests_for_paths` | Direct and grouped paths respect hashes. | `registration_and_reverse_index` |
| `Store::save_inventory, inventories_of` | The source scopes its tests, rows and key. | `inventories_are_scoped_by_source` |
| `Store::save_feedback, save_finding, findings, save_invocation` | Repeated feedback replaces its message. Independent findings append and a summary can be saved. | `feedback_replaces_and_findings_append` |
| `Paths::readers` | A registration is found by the kind and name of each row it recorded: a probe, a listing or an opened file. | `readers_are_found_by_the_kind_of_row_they_recorded` |
| `Paths::readers` | For a declared outside file, the tests built from it are its readers too | `cjin-procedure: a_changed_outside_build_input_picks_the_tests_built_from_it` |
