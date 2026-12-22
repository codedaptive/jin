# cjin-store

Interface. The shared suite in `cjin-store-contract/tests/` covers `cjin-store-db` and `store-memory`. Cases that need database tables, including older stores, repair, shared input damage and tied times with unusable records, run only on `cjin-store-db`. For unusable newest records, `support::damaged` exercises both stores using SQL and `Memory::lose`.

| Public operation | Condition | Test |
|---|---|---|
| `Receipts::save_receipt, receipt, receipt_for, latest_receipt` | Saving the same receipt again keeps its ID. Exact node, level and code select the newest receipt; node and level alone the newest saved. Each file's hash and each declared outside hash survive. | `receipts_keep_the_newest_exact_match_with_their_file_and_outside_hashes` |
| `Observations::observations_of, RegistrationIndex::registrations_of` | Only named tests contribute history, keys and durations. | `history_is_scoped_to_named_tests` |
| `Observations::observation_of(id)` | Returns `Ok(Some(StoredObservation))` even for a forgotten observation, or `Ok(None)` for an unknown ID. `StoredOutcome` is `Result`, `Skip` or `Damaged(reason)`. | `observation_by_id` |
| `classify_outcome` | Recognizes current skips and legacy errors that report a skip. Other outcomes keep their result text. | `classifies_current_and_legacy_skips_and_preserves_results` |
| `Store::save_run, observations_of` | Concurrent writers append distinct IDs and leave one registration. | `concurrent_observations_survive` |
| `Store::forget_test` | Hides only observations of selected keys and keeps registrations. | `forget_only_selected_keys` |
| `Observations::save_runs_replacing(runs, replaced, kept)` | Forgets observations for the named test and key pairs and saves the runs in one write, all or nothing. Kept IDs stay. Each replaced key is decided by the run the batch saves for that key: if the run saved for a key is a skip, only that key's passes are forgotten; any other run, or no run for that key, forgets the key whole. | `replaced_in_one_write`, `skip_forgets_older_pass_keeps_failure`, `skip_on_one_key_keeps_its_failure_when_another_key_passes`, `pass_on_one_key_forgets_its_failure_when_another_key_skips`, `replaced_key_without_a_run_is_forgotten_and_unreplaced_key_stands`, `failed_save_keeps_the_old` |
| `Observations::forget_passes(tests)` | Forgets only passes for the named tests and keys. Returns the number newly forgotten, zero on repeat. | `forget_passes_keeps_failures`, `forget_passes_other_tests_untouched` |
| `Forgetting` | `all` selects every outcome; `passes` selects only passes. `replacing(runs, test, key, kept)` excludes kept IDs and selects only passes if the last run in the batch for that test and key was a skip, including a legacy skip. Otherwise it selects all remaining outcomes. | `forgets` |
| `to_remove` | Skips, including legacy skip errors, do not use result slots. Skip-only codes use the cutoff for all codes; other codes use the result cutoff (SPEC 4.23). | `skip_retention_keeps_results_and_discards_the_oldest_skip`, `skip_retention_keeps_five_results_before_later_skips`, `skip_retention_removes_old_skip_without_removing_results`, `skip_retention_keeps_five_results_before_a_legacy_skip_error` |
| `to_remove` | No rule keeps a forgotten result. A tie for newest among all codes or among result codes removes every forgotten result, and even a retained dispute loses its forgotten rows. | `removes_only_expired_results_and_unused_codes` |
| `Store::registrations_of, rows_of` | Duration, keys and input rows survive a save. | `registration_and_reverse_index` |
| `Paths::groups_of, tests_for_paths` | Direct and grouped paths respect hashes. | `registration_and_reverse_index` |
| `Store::save_inventory, inventories_of` | The source scopes its tests, rows and key. | `inventories_are_scoped_by_source` |
| `Store::save_feedback, save_finding, findings, save_invocation` | Repeated feedback replaces its message. Independent findings append and a summary can be saved. | `feedback_replaces_and_findings_append` |
| `Paths::readers` | A registration is found by the kind and name of each row it recorded: a probe, a listing or an opened file. | `readers_are_found_by_the_kind_of_row_they_recorded` |
| `Paths::readers` | For a declared outside file, the tests built from it are its readers too | `cjin-procedure: a_changed_outside_build_input_picks_the_tests_built_from_it` |
