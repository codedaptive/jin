# store-memory

Development stand-in. The shared suite in `cjin-store-contract/tests/` covers `cjin-store-db` and `store-memory`. Cases that need database tables, including older stores, repair, shared input damage and tied times with unusable records, run only on `cjin-store-db`. For unusable newest records, `support::damaged` exercises both stores using SQL and `Memory::lose`.

Only the stand-in has `Memory::lose`. It marks one record, without tracking shared inputs. In the database, losing a shared row or set affects every record that reads it. Neither store uses an affected registration as proof. A forget based on readable registrations omits damaged keys. If given the key explicitly, `forget_test` can still mark and count observations in either store. Differences in which keys remain readable can change what is forgotten and counted, not the verdict.

| Public operation | Condition | Test |
|---|---|---|
| `History::prune_all` | Prunes a snapshot while readers see the original. A successful prune swaps the snapshot in under a short lock. Prior writes not selected for removal survive, and a waiting write can land after the swap. | `reads_see_the_original_and_prior_writes_survive_the_swap`, `a_waiting_write_lands_after_the_swap` |
| `History::start_call, BuildReads::build_reads` | A build lookup miss can read during a prune. A hit refreshes the build and waits like other writes. If the prune still holds at the deadline, the write latches `a prune is running`; later calls return that fault without waiting again. | `reads_see_the_original_and_prior_writes_survive_the_swap`, `execute_latches_a_prune_timeout`, `lock_checks_for_prune_completion_before_the_deadline` |
| `History::prune_all` | A second full prune is refused while the first runs and latches `a prune is running`. | `a_second_prune_is_refused_before_the_first_finishes` |
| `Receipts::save_receipt, receipt, receipt_for` | Saving the same receipt again keeps its ID. Exact node, level and code select the newest receipt. | `receipts_keep_the_newest_exact_match_with_their_file_and_outside_hashes` |
| `Receipts::save_receipt, save_receipt_with_caller_env, save_receipt_with_config` | Saving again without a config digest clears the stored digest. If a caller environment name contains `=`, the store refuses the save and leaves existing data unchanged. | `plain_resave_drops_the_digest`, `caller_env_resave_drops_the_digest`, `caller_env_name_with_equals_is_refused` |
| `Receipts::config_digest_of_receipt` | Returns the saved digest or `None` for an unknown receipt or one without a digest. | `round_trip`, `absent` |
| `Observations::observations_of, RegistrationIndex::registrations_of` | Only named tests contribute history, keys and durations. | `history_is_scoped_to_named_tests` |
| `Memory::lose(Damage)` | `SetGone` and `RowGone` mark the named record's inputs lost. Returns `Ok(true)` for a saved record and `Ok(false)` otherwise. Saving that test and key again clears the mark. | `lose_marks_existing_inputs_and_save_restores_them` |
| `Observations::observation_of(id)` | Returns `Ok(Some(StoredObservation))` even for a forgotten observation. `StoredOutcome` is `Result` or `Skip`, never `Damaged`. Unknown IDs return `Ok(None)`. | `observation_by_id` |
| `Store::save_run, observations_of` | Concurrent writers append distinct IDs and leave one registration. | `concurrent_observations_survive` |
| `Store::forget_test` | Hides only observations of selected keys and keeps registrations. | `forget_only_selected_keys` |
| `Store::registrations_of, rows_of` | Duration, keys and input rows survive a save. | `registration_and_reverse_index` |
| `RegistrationIndex::latest_keys, registrations_of` | If the newest record has lost inputs, both `latest_keys` and `registrations_of().latest_key` return `Newest::Unusable`, never an older key. Only readable records remain in `by_test`, including older rows. | `latest_keys_never_falls_back_from_an_unusable_newest_key` |
| `RegistrationIndex::latest_keys, Observations::unsettled_among` | A skipped newest record with intact inputs answers its key as usable, and `unsettled_among` does not name its test. | `a_skipped_newest_with_intact_inputs_is_usable_and_settled` |
| `Observations::unsettled_among` | Names a test matching a requested prefix if its newest record is unusable and it has an unforgotten pass or skip. A test with all observations forgotten is not named (SPEC 6.7, 12.3). | `unsettled_among_names_a_test_whose_newest_record_is_unusable_even_when_it_passed` |
| `Paths::groups_of, tests_for_paths` | Direct and grouped paths respect hashes. | `registration_and_reverse_index` |
| `Store::save_inventory, inventories_of` | The source scopes its tests, rows and key. | `inventories_are_scoped_by_source` |
| `Store::save_feedback, save_finding, findings, save_invocation` | Repeated feedback replaces its message. Independent findings append and a summary can be saved. | `feedback_replaces_and_findings_append` |
| `Paths::readers` | A registration is found by the kind and name of each row it recorded: a probe, a listing or an opened file. | `readers_are_found_by_the_kind_of_row_they_recorded` |
