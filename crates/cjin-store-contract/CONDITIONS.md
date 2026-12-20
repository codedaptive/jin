# cjin-store-contract

Development contract. This test-only package exports no library API. The shared suite in `cjin-store-contract/tests/` covers `cjin-store-db`, `store-memory`.

| Public operation | Condition | Test |
|---|---|---|
| `Receipts::save_receipt, receipt, receipt_for, latest_receipt` | Saves are idempotent. Exact node, level and code select the newest receipt; node and level alone the newest saved. Each file's hash and each declared outside hash survive. | `receipts_keep_the_newest_exact_match_with_their_file_and_outside_hashes` |
| `Observations::save_runs, Receipts::receipt, receipt_for, latest_receipt` | A result that is not a pass removes, in the same transaction, every receipt holding a result of its test and every receipt that relied on a removed one, up to the top; other receipts stay (ruling 35). | `a_result_that_did_not_pass_removes_every_receipt_that_stood_on_it_and_above` |
| `Receipts::save_receipt` | Refused (`REFUSED_RECEIPT`) when a result it holds has a failure recorded under the same registration and not forgotten, or a receipt below it is not stored. | `a_receipt_on_a_disputed_result_or_a_missing_receipt_below_is_refused` |
| `Receipts::save_receipt, receipt` | A receipt keeps whether it stands for every test of its node at its level. | `a_receipt_keeps_what_it_stands_for` |
| `Observations::observations_of, RegistrationIndex::registrations_of` | Only named tests contribute history, keys and durations. | `history_is_scoped_to_named_tests` |
| `open_store` | A version 2 reader sees evidence without receipts. A writer keeps evidence, drops obsolete tables and enables receipts with their file and outside hashes, indexed inputs and receipt indexes (version 5). | `version_two_changes_only_on_a_writing_open` |
| `Store::save_run, observations_of` | Concurrent writers append distinct IDs and leave one registration. | `concurrent_observations_survive` |
| `Store::forget_test` | Hides only observations of selected keys and keeps registrations. | `forget_only_selected_keys` |
| `Store::registrations_of, rows_of` | Duration, keys and input rows survive a save. | `registration_and_reverse_index` |
| `Store::groups_of, tests_for_paths`, `groups_for` | Only the groups asked for are read; direct and grouped paths respect hashes. | `registration_and_reverse_index` |
| `Store::save_inventory, inventories_of` | The source scopes its tests, rows and key. | `inventories_are_scoped_by_source` |
| `Store::save_feedback, save_finding, findings, save_invocation` | Repeated feedback replaces its message. Independent findings append and a summary can be saved. | `feedback_replaces_and_findings_append` |
| `Store::save_runs` | Two overlapping sets share the common read, keep distinct outputs and select only readers of the changed version. | `overlapping_sets_keep_their_own_readers_and_outputs` |
| `Paths::readers` | A registration is found by the kind and name of each row it recorded: a probe, a listing or an opened file. | `readers_are_found_by_the_kind_of_row_they_recorded` |
| `unsettled_among` | Only tests of the prefixes are read; no prefix, no test. | `unsettled_among_names_each_test_of_the_prefixes_holding_a_result_not_forgotten_that_is_not_a_pass` |
| `unsettled_among` | A test of the prefixes whose newest record is unusable is named even when every stored result passed; one whose results are all forgotten is not (SPEC 6.7, 12.3). | `unsettled_among_names_a_test_whose_newest_record_is_unusable_even_when_it_passed` |
