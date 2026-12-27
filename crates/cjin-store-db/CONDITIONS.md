# cjin-store-db

Implementation. The shared suite in `cjin-store-contract/tests/` covers `cjin-store-db`, `store-memory`. Additional checks live in this crate.

| Public operation | Condition | Test |
|---|---|---|
| `open_store` | A writing open records schema version 14. The upgrade from 11 adds the nullable `crate_builds.time` column; existing builds survive undated. There is no prune marker table. | `writing_open_records_the_schema_version`, `writing_open_upgrades_version_eleven_builds_without_losing_them`, `writing_open_keeps_no_prune_running_table` |
| `open_store`, `BuildReads::build_writes, save_build_writes` | Schema 14 adds the table `build_writes(unit, files)`, one row per unit. A read-only open of a version 13 store, which has no such table, reads every unit empty. A writing open of it upgrades to 14, reads empty, then keeps what is saved. | `version_thirteen_read_only_is_empty_and_write_open_upgrades` |
| `BuildReads::build_writes, save_build_writes` | A read-only handle reads the saved list and refuses a save with `ReadOnlyRefusal`, as `save_build_reads` is refused; a later open still reads the list. A handle latched by a spent read budget, read-only or writing, answers both calls with the held fault, not a `ReadOnlyRefusal`, and the stored list stays. | `read_only_build_writes_are_readable_but_cannot_be_replaced`, `read_only_latched_build_writes_answer_the_held_fault`, `write_mode_latched_build_writes_answer_the_held_fault` |
| `open_store` | A store path holding a file whose first bytes are not the SQLite header is refused as `Unreadable` with `<path> is not a store Jin can read`, in both modes and for a file shorter than the header, only when nothing sits at `db.key` beside it; the reason names no key and the file's bytes are unchanged. With something at `db.key` (a keyed store is valid) the open's own key reason stands. An empty file is not read as foreign. | `non_sqlite_store_is_unreadable_without_changing_bytes`, `non_sqlite_store_with_key_beside_keeps_the_key_reason`, `not_a_store_tells_a_sqlite_header_from_other_bytes` |
| `open_store` | Both modes refuse a recorded version 12. A writing open reports `unknown schema 12` and leaves the version at 12. | `writing_open_of_unwritten_version_twelve_is_refused_and_leaves_it_at_twelve`, `read_only_open_refuses_unwritten_schema_version_twelve` |
| `open_store ReadOnly`, `BuildReads::programs, build_reads` | ReadOnly declares `test_programs` and `crate_builds` but does not create them. If absent, `programs` returns an empty set and `build_reads` returns `None`. | `read_only_missing_build_tables_answer_empty` |
| `History::prune_all` | Holds `File::try_lock` on `<store>.prune-lock` through the walk and vacuum. A second full prune meeting the lock removes nothing and reports `a prune is running`. | `only_one_handle_can_hold_the_lock_until_drop`, `a_prune_all_meeting_a_held_prune_lock_removes_nothing`, `a_reader_open_during_prune_all_neither_faults_nor_latches_and_releases_the_lock` |
| `History::start_call, Observations::save_run` | A writer that times out busy probes `<store>.prune-lock` with `try_lock_shared`. An exclusive hold latches `a prune is running`; a free or missing lock leaves the ordinary write fault. A failed probe reports a fault naming the lock file. | `only_an_exclusive_lock_counts_as_a_prune`, `only_busy_during_a_prune_latches_prune_running`, `a_failed_probe_names_the_sidecar`, `a_running_prune_latches_a_write_that_times_out` |
| `History::prune_all` | Killing the pruning process mid-walk leaves no partial changes or held lock. A new full prune can proceed. | `a_prune_killed_mid_walk_leaves_nothing_half_made_and_no_lock` |
| `Receipts::save_receipt, receipt, receipt_for, latest_receipt` | Saving the same receipt again keeps its ID. Exact node, level and code select the newest receipt; node and level alone the newest saved. Each file's hash and each declared outside hash survive. | `receipts_keep_the_newest_exact_match_with_their_file_and_outside_hashes` |
| `Receipts::save_receipt, save_receipt_with_caller_env, save_receipt_with_config` | Saving again without a config digest clears the stored digest. If a caller environment name contains `=`, the store refuses the save and leaves existing data unchanged. | `plain_resave_drops_the_digest`, `caller_env_resave_drops_the_digest`, `caller_env_name_with_equals_is_refused` |
| `Receipts::config_digest_of_receipt` | Returns the saved digest or `None` for an unknown receipt or one without a digest. Stores that predate caller environments also return `None`. | `round_trip`, `absent` |
| `Observations::observations_of, RegistrationIndex::registrations_of` | Only named tests contribute history, keys and durations. | `history_is_scoped_to_named_tests` |
| `Observations::observation_of(id)` | Returns `Ok(Some(StoredObservation))` for a saved observation that is not forgotten, or `Ok(None)` for a forgotten or unknown ID. `StoredOutcome` is `Result`, `Skip` or `Damaged(reason)`. A non-text outcome, or an outcome other than `pass`, `fail`, `error` or `skipped` (`Damaged` with `unknown outcome`), counts as damage, as do a reason that is not text or not one Jin writes, and missing or non-text output, whatever the outcome. A failed query returns `Err`. | `observation_by_id`, `an_unknown_outcome_reads_as_damaged_on_both_paths` |
| `open_store` | A reader of a block-based store that predates receipts sees evidence without receipts. A writer keeps evidence, drops obsolete tables and enables receipts with their file and outside hashes. | `version_two_changes_only_on_a_writing_open` |
| `Store::save_run, observations_of` | Concurrent writers append distinct IDs and leave one registration. | `concurrent_observations_survive` |
| `Store::forget_test` | Hides only observations of selected keys and keeps registrations. With a note and at least one observation cleared, the clearing and the forgotten finding are one write: both are kept or neither. With no note, or nothing cleared, no finding is written. One transaction; a failure inside it keeps neither. | `forget_only_selected_keys`, `forget_test_note_cases`, `forget_test_note_insert_failure_rolls_back`, `forget_test_note_read_only_refusal_keeps_observation` |
| `Store::registrations_of, rows_of` | Duration, keys and input rows survive a save. | `registration_and_reverse_index` |
| `Paths::groups_of, tests_for_paths` | Direct and grouped paths respect hashes. | `registration_and_reverse_index` |
| `Store::save_inventory_needing, inventories_of` | The source scopes its tests, ignored tests, needs-features map (package::target to root folder), rows and key. On the database, a listing whose tests column does not decode as the three-part form (an earlier two-part form, or text that does not parse) is missing and its root is listed again. Memory holds typed listings and cannot hold one. | `inventories_are_scoped_by_source`, `an_earlier_form_inventory_row_reads_as_missing_and_is_listed_again`, `a_tests_column_in_an_unknown_shape_reads_as_missing` |
| `Store::save_feedback, save_finding, findings, save_invocation` | Repeated feedback replaces its message. Independent findings append and a summary can be saved. | `feedback_replaces_and_findings_append` |
| `open_store, store_path` | Read-only open cannot create a missing database. Write creates it and a compatible reader reopens it. | `existing_version_reopens_read_only` |
| `open_store` | A store written by a newer Jin, at a schema one above the version this Jin writes, is refused as newer for both readers and writers. The test reads that version from a store this Jin has just written, so it holds at every schema bump. | `future_jin_schema_is_refused` |
| `Store::save_runs, save_inventory_needing` | A large set in opposite orders has one address across discovery and two batches. | `a_large_repeated_set_is_stored_once_across_batches_and_discovery` |
| `open_store` | A database whose inputs sit only in dictionary blocks has them indexed on its first writing open; its readers, rows and groups answer as before. | `inputs_kept_in_blocks_are_indexed_on_the_first_writing_open` |
| `Store::save_runs` | A failure writing the last output leaves no partial registration, observation or reader. The retry succeeds. | `a_late_output_error_rolls_back_the_entire_batch` |
| `open_store` | A database with per-test rows answers before and after upgrade. A new registration coexists with the old one. | `a_recorded_version_one_store_keeps_results_and_reverse_lookups_after_upgrade` |
| `Store::rows_of` | Missing or invalid shared sets return no rows. | `a_missing_or_invalid_input_set_cannot_supply_a_match` |
| `History::prune` | The first step deletes forgotten results even when it defers removing their code. | `a_forgotten_result_on_a_deferred_code_goes_in_the_first_step` |
| `Paths::readers, tests_for_paths, built_from` | Read-only lookups follow input links even before the dictionary is indexed. Each call decodes the legacy blocks at most once, including when following groups. | `an_older_store_read_only_finds_the_readers_of_a_row`, `rows_caches_the_gapless_decodable_prefix` |
| `Paths::tests_for_paths` | A group whose linked set has unreadable members or refers beyond the readable blocks can select its owner for any path. | `an_older_store_with_a_damaged_group_set_picks_the_group_owner_for_any_path` |
| `open_store` | A writing open keeps a block-based store usable despite a gap, an undecodable block or unparseable set members. | `a_writing_open_of_an_older_store_with_damaged_inputs_keeps_the_store_usable` |
| `open_store` | The upgrade that replaces raw environment values with digests deletes any `input_blocks` or `crate_builds` row it cannot decode. | `a_version_ten_writing_open_drops_an_undecodable_block_and_its_raw_token` |
| `open_store` | A writing open marks unreadable sets in the reverse index and records that repair is complete. Later opens skip the repair when the indexed dictionary is populated. | `the_repair_runs_only_on_the_first_writing_open` |
| `Paths::readers` | A registration is found by the kind and name of each row it recorded: a probe, a listing or an opened file. | `readers_are_found_by_the_kind_of_row_they_recorded` |
| `RegistrationIndex::registrations_of` | Two newest registrations saved before the upgrade in one millisecond answer nothing until the test runs again | `a_tie_between_registrations_from_before_the_upgrade_answers_nothing` |

## Recording layout

Each distinct input triple has a position in an append-only dictionary, `input_rows`, indexed by kind, name and
hash. Older linked stores keep the dictionary in `input_blocks`. Readers and the first writing open use only
consecutive blocks starting at zero and stop at the first gap or decode failure. The writer copies those rows
into `input_rows`. A sorted list of positions has one SHA-256 address in `input_sets`, and
`input_members` indexes each set by the positions it holds. The address is local to this database.
`input_links` associates that set with a test registration, a discovery or a group, indexed by digest.
The readers of a row are found through those indexes: its positions, the sets holding them, the links to those
sets, and through a group the links to the group's row. A test's registrations, a group or an inventory are read
by owner. Indexed lookups fetch the requested positions. Before indexing, reverse lookups scan the sets and
use the rows decoded once for that call. They include sets with invalid members or positions beyond those rows.
A writer prepares the batch before taking the write lock, reading only the positions of the rows it writes. If
another writer added rows in the meantime, the writer prepares again before committing any results.
Every result other than a pass or skip removes, in the same transaction, the receipts holding a result of its test
(`receipt_tests`) and every receipt above them (`receipt_children`).

A writer upgrades a database with per-test rows without copying the old per-test rows or changing proof keys.
Lookups combine the original tables and new links. Existing data keeps its original disk footprint.
A reader that predates input links can still read an untouched database. After the upgrade, old binaries refuse the newer schema.
