# cjin-store-db

Implementation. The shared suite in `cjin-store-contract/tests/` covers `cjin-store-db`, `store-memory`. Additional checks live in this crate.

| Public operation | Condition | Test |
|---|---|---|
| `Receipts::save_receipt, receipt, receipt_for, latest_receipt` | Saves are idempotent. Exact node, level and code select the newest receipt; node and level alone the newest saved. Each file's hash and each declared outside hash survive. | `receipts_keep_the_newest_exact_match_with_their_file_and_outside_hashes` |
| `Observations::observations_of, RegistrationIndex::registrations_of` | Only named tests contribute history, keys and durations. | `history_is_scoped_to_named_tests` |
| `open_store` | A version 2 reader sees evidence without receipts. A writer keeps evidence, drops obsolete tables and enables receipts with their file and outside hashes (version 4). | `version_two_changes_only_on_a_writing_open` |
| `Store::save_run, observations_of` | Concurrent writers append distinct IDs and leave one registration. | `concurrent_observations_survive` |
| `Store::forget_test` | Hides only observations of selected keys and keeps registrations. | `forget_only_selected_keys` |
| `Store::registrations_of, rows_of` | Duration, keys and input rows survive a save. | `registration_and_reverse_index` |
| `Store::all_groups, tests_for_paths` | Direct and grouped paths respect hashes. | `registration_and_reverse_index` |
| `Store::save_inventory, inventories_of` | The source scopes its tests, rows and key. | `inventories_are_scoped_by_source` |
| `Store::save_feedback, save_finding, findings, save_invocation` | Repeated feedback replaces its message. Independent findings append and a summary can be saved. | `feedback_replaces_and_findings_append` |
| `open_store, store_path` | Read-only open cannot create a missing database. Write creates it and a compatible reader reopens it. | `existing_version_reopens_read_only` |
| `open_store` | A future ccjin schema is refused for both readers and writers. | `future_jin_schema_is_refused` |
| `Store::save_runs, save_inventory` | A large set in opposite orders has one address across discovery and two batches. | `a_large_repeated_set_is_stored_once_across_batches_and_discovery` |
| `open_store` | A database whose inputs sit only in dictionary blocks has them indexed on its first writing open; its readers, rows and groups answer as before. | `inputs_kept_in_blocks_are_indexed_on_the_first_writing_open` |
| `Store::save_runs` | A failure writing the last output leaves no partial registration, observation or reader. The retry succeeds. | `a_late_output_error_rolls_back_the_entire_batch` |
| `open_store` | A recorded version 1 database answers before and after upgrade. A new registration coexists with the old one. | `a_recorded_version_one_store_keeps_results_and_reverse_lookups_after_upgrade` |
| `Store::rows_of` | Invalid or missing shared sets return errors. | `a_missing_or_invalid_input_set_cannot_supply_a_match` |

## Recording layout

Each distinct input triple has a position in an append-only dictionary, `input_rows`, indexed by kind, name and
hash (schema 5; schema 2 to 4 kept it in `input_blocks` of up to 512 triples, which a writer copies into
`input_rows` once on its first open). A sorted list of positions has one SHA-256 address in `input_sets`, and
`input_members` indexes each set by the positions it holds. The address is local to this database.
`input_links` associates that set with a test registration, a discovery or a group, indexed by digest.
The readers of a row are found through those indexes: its positions, the sets holding them, the links to those
sets, and through a group the links to the group's row. A test's registrations, a group or an inventory are read
by owner and fetch only their own positions. Nothing reads every set or the whole dictionary.
A writer prepares the batch before taking the write lock, reading only the positions of the rows it writes. If
another writer added rows in the meantime, the writer prepares again before committing any results.
Every result that is not a pass removes, in the same transaction, the receipts holding a result of its test
(`receipt_tests`) and every receipt above them (`receipt_children`).

A writer upgrades a version 1 database without copying the old per-test rows or changing proof keys.
Lookups combine the original tables and new links. Existing data keeps its original disk footprint.
A version 1 reader can still read an untouched database. After the upgrade, old binaries refuse the newer schema.
| `Paths::readers` | A registration is found by the kind and name of each row it recorded: a probe, a listing or an opened file. | `readers_are_found_by_the_kind_of_row_they_recorded` |
| `RegistrationIndex::registrations_of` | Two newest registrations saved before the upgrade in one millisecond answer nothing until the test runs again | `a_tie_between_registrations_from_before_the_upgrade_answers_nothing` |
