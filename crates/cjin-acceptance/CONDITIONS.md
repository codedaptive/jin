# §15 acceptance conditions

Each row for both languages names a module under `tests/acceptance`.
Append `::rust` or `::python` to get the individual case. Each case creates
its own Git repository and exercises the public command.

| Condition | Both runners |
| --- | --- |
| One changed source selects only its reader | `selection::one_file_selects_only_its_reader` |
| An unchanged proof runs nothing | `selection::unchanged_proof_runs_nothing` |
| Returning to either branch reuses its result ID | `selection::returning_to_either_branch_reuses_its_result` |
| Failure is reused until its input changes | `selection::failure_stays_failed_without_rerunning` |
| Adding a test runs it once and registers it | `selection::new_test_runs_once_and_registers` |
| Deleting production source names the stranded test and file | `selection::deleted_source_names_the_stranded_test` |
| Removing a test drops its ID | `selection::removed_test_leaves_the_inventory` |
| A runtime data edit selects the reader | `runtime::changed_data_reruns_only_its_reader` |
| A skip is an error and fails the gate | `runtime::skipping_is_an_error_and_never_proves` |
| A 61-test plan names two batches, and an edit adds just its reader | `batches::sixty_one_tests_need_two_batches` |
| The merged tip needs three batches and planning cannot prove it | `batches::merged_tip_needs_three_batches` |
| Tracer startup failure refuses before execution | `runtime::tracer_start_failure_refuses_before_test_execution` |
| An edit during a run discards its observation | `runtime::editing_an_input_during_the_run_refuses_the_result` |
| File lookup returns the reader and its result ID | `selection::tests_for_returns_only_the_matching_reader` |
| Multiple first opens share a usable store | `concurrency::simultaneous_first_opens_agree_recording_is_needed` |
| Two processes produce conflicting outcomes on the same input | `concurrency::conflicting_writers_leave_a_dispute` |

| Condition | Language-specific case |
| --- | --- |
| 61 new tests per language run once across exits 5 and 0, including a newly selected reader | `batch-drive` and `batch-drive python` |
| The merged tip for each language runs 60, 60 and 1, with a closed gate before every batch | `batch-drive` and `batch-drive python` |
| Ignored Rust names appear as findings outside the inventory | `identity::ignored_rust_test_is_a_finding_outside_the_inventory` |
| A test listing its own directory still depends on the members | `runtime::a_user_listing_in_the_collection_directory_still_counts` |
| New pytest setup affects an existing test | `runtime::new_conftest_changes_an_existing_test` |
| A new Python module shadows an import | `runtime::a_new_module_shadows_the_original_import` |
| Python runtime reads exceed 200 files | `runtime::reading_over_two_hundred_worktree_files_gets_wide_feedback` |
| Three Rust includes select the test and a fourth file does not | `graph::three_includes_track_each_input_and_ignore_the_fourth` |
| Linked transitive source | `graph::transitive_local_library_changes_rerun_the_test` |
| Build-only dependency | `graph::changing_a_build_only_dependency_reruns_the_test` |
| Procedural macro | `graph::changing_a_procedural_macro_reruns_the_test` |
| Included documentation | `graph::changing_included_documentation_reruns_the_linked_test` |
| Local path dependency outside Git, using §6.2 scheduled proof | `graph::outside_path_dependency_changes_rerun_the_linked_test` |
| Crate exceeds 20 source files | `feedback::twenty_one_source_files_get_a_split_recommendation` |
| Recommendations off leaves the finding intact | `feedback::disabling_recommendations_keeps_the_broad_finding` |
| Duplicate names in separate packages | `identity::equal_names_in_two_cargo_packages_stay_apart`, `identity::equal_names_in_two_python_packages_stay_apart` |
| Only the Rust unit test needs its test-only module | `identity::a_unit_test_registers_its_test_only_module` |
| Two individually identified doctests register a documentation include | `identity::doctests_run_alone_and_register_included_examples` |
| Longest path exceeds configured depth | `feedback::above_max_depth_warns_with_the_longest_path` |
| Library, interface, types and helper fit the limit | `feedback::library_at_max_depth_gets_no_warning` |
| Declared program is exempt from depth warnings | `feedback::a_declared_program_gets_no_depth_warning` |
| Dev-dependency cycle has finite measured depth | `feedback::dev_dependency_cycle_has_a_finite_depth` |

## Release checks outside the fixture interface

- The merge case performs Nagatha's sequence locally. It cannot certify the deployed integration worker.
- Concurrent migration and a writer exceeding the 30-second busy timeout belong to the database tests.
  The CLI exposes neither a prior schema nor a way to hold a write transaction.
  The outer runner also stops a test at 30 seconds. §10 reserves database access to Jin.
- The tracer's platform qualification in detail §13 case 10 requires per-process attribution and
  lost-record injection in procio. Public cjin reports expose test registrations and outcomes.
- Dan's median of at most 20 tests over the next 20 real changes after recording requires Dan's history.
  A synthetic repository cannot supply that measurement.
