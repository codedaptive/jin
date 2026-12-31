# §15 acceptance conditions

Each row for both languages names a module under `tests/acceptance`.
Append `::rust` or `::python` to get the individual case. Each case creates
its own Git repository, indexed by Ting, and exercises the public command at level zut. A fixture's test files
declare their level; `record` is the first proof, a full run, after which each proof runs only what the change needs.

| Condition | Both runners |
| --- | --- |
| One changed source selects only its reader | `selection::one_file_selects_only_its_reader` |
| An unchanged proof runs nothing | `selection::unchanged_proof_runs_nothing` |
| Returning to either branch is answered by its receipt | `selection::returning_to_either_branch_is_answered_by_its_receipt` |
| A failure is reused until its input changes; setting the code back reruns the test rather than answering from the older pass | `selection::failure_stays_failed_without_rerunning` |
| Adding a test runs it once and registers it | `selection::new_test_runs_once_and_registers` |
| Deleting production source names the stranded test and file | `selection::deleted_source_names_the_stranded_test` |
| Removing a test drops its ID | `selection::removed_test_leaves_the_inventory` |
| A runtime data edit selects the reader | `runtime::changed_data_reruns_only_its_reader` |
| 61 new tests all run in one proof (no cap, ruling 47) | `no_cap::sixty_one_new_tests_run_in_one_proof` |
| A tracer that cannot start runs the test untraced and names the fault | `runtime::a_tracer_that_cannot_start_runs_the_test_untraced_and_names_the_fault` |
| An edit during a run is not kept, exits 5 and leaves the test to run | `runtime::editing_an_input_during_the_run_is_not_kept` |
| A test that edits its input and fails exits 1. Jin keeps the failure as evidence only. The next call reruns the test, and so does a call after the original input is restored | `runtime::editing_an_input_and_then_failing_keeps_the_failure` |
| File lookup returns the reader and its result ID | `selection::tests_for_returns_only_the_matching_reader` |
| Two processes produce conflicting outcomes on the same input; `prove` answers the dispute, `proven` holds nothing, `forget` clears it | `concurrency::conflicting_writers_leave_a_dispute` |
| A file's cases share one registration; a new isolation runs nothing | `file_recording::the_file_union_reopens_both_cases_once_and_a_new_isolation_reruns_nothing` |
| A run whose input changed while it ran exits 5 and runs again on the next call; a left child keeps the test's own outcome | `outputs::editor_runs_again_until_its_input_settles`, `outputs::left_child_keeps_the_tests_own_outcome` |

| Condition | Language-specific case |
| --- | --- |
| A skip is counted and named, is no result, and runs again at the next full run | `runtime::a_skip_is_counted_and_is_no_result` |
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
| Duplicate names in separate packages | `identity::equal_names_in_two_cargo_packages_stay_apart`, `identity::equal_names_in_two_python_packages_stay_apart` |
| A Rust unit test in a product file runs as a zut test of its file, with one feedback line on the cost and the fix (ruling 19) | `identity::a_unit_test_in_a_product_file_runs_with_its_feedback_line` |
| A doctest runs as a test of the product file rustdoc names, said once | `identity::a_doctest_in_a_product_file_runs_with_one_feedback_line` |

## Release checks outside the fixture interface

- The merge case performs Nagatha's sequence locally. It cannot certify the deployed integration worker.
- Concurrent migration and a writer exceeding the 30-second busy timeout belong to the database tests.
  The CLI exposes neither a prior schema nor a way to hold a write transaction.
  The outer runner also stops a test at 30 seconds. §10 reserves database access to Jin.
- The tracer's platform qualification in detail §13 case 10 requires per-process attribution and
  lost-record injection in procio. Public cjin reports expose test registrations and outcomes.
- Dan's median of at most 20 tests over the next 20 real changes after recording requires Dan's history.
  A synthetic repository cannot supply that measurement.

## Removed with the recording run and whole-repository planning (k3)

- The batch drive (`batch-drive`), the batch announcement and `proven <commit>` over a merged tip.
- A changed caller variable (`SSH_AUTH_SOCK`) reopening its reader: only an edit of the code or the test, or of a
  declared outside file, makes a result stale.

| Condition | Case |
| --- | --- |
| A trace Jin cannot read keeps the test's result (an error when it reported nothing) and names the fault once | `faults::a_trace_jin_cannot_read_keeps_the_result_and_names_the_fault` |
| Two proofs sharing a Cargo target never wait: the second builds in a folder of its own, and both pass | `locking::a_second_proof_on_a_held_target_builds_in_a_folder_of_its_own` |
| trial 1 | Each defect of TRIAL-1.md, done again as the tester did it, with what rulings 61 to 68 say | `trial::*` |
| trial 2 | Each defect of TRIAL-2.md, done again as the tester did it, with what rulings 75 to 78 say | `trial2::*` |
| k11 review | Its Cargo and Swift items (ruling 79, build inputs apart from reads, a failure kept when a new program is learned, a Swift source added), and the Cargo placements met proving ting | `review_k11::*` |
| trial 3 | Each defect of TRIAL-3.md, done again as the tester did it, with what rulings 81 to 85 say | `trial3::*`, `review_k12_swift::*`, `review_k12_cargo::*` |
| k12 review | Its procedure items that need git's bytes and a real listing: a verified declaration only, a declaration moved to another level, a plan right after a failed `init` | `review_k12::*` |
| k12 review, Swift | Ruling 82 (init and prove through the runner root's manifest, never a nested one), a source in a new subfolder of a target picks its tests, a file added where the target excludes picks none | `review_k12_swift::*` |
| k13 review | Its procedure items end to end: undeclared Python and integration test files refused by a plan, a Cargo compile failure recorded by `prove` and `init`, a declaration moved to a level with no receipt, `tests-for` by the latest real placement | `review_k13::*` |
| k13 review, pytest | A test whose assertion fails and whose teardown then raises is stored as a failure with the assertion's message, run alone and beside a passing test of its file, and answered so | `review_k13_pytest::*` |
| k13 review, Cargo | What a test is built from follows what its own harness links: a dev-dependency only one harness links picks no other harness's test, a library edit picks no test of a harness that does not link it | `review_k13_cargo::*` |
| Trial 4 (rulings 86 to 90) | A zone of 2,000 paths planned right after `init`, and a change selecting 2,000 test files; new Swift tests slower than their limit under `--within`: each call keeps to the bound, stores the slow test as its error, never says nothing was launched, and leaves no process running; a test Ting cannot place gets its line from `init --undeclared` and runs once declared; `init` names the folder of the tests it places and its split example keeps them with their code | `trial4::*` |
| k14 review | A file added after the stored listing is not yet known to a plan, and a refused file is not counted; a declaration moved to a repository level is proved there; a file that only changed since another level's receipt is no move | `review_k14::*` |
| k14 review, Swift | A folder SwiftPM does not build leaves a stored failure standing; a new source is not hidden by a non-member added first; a plan runs no SwiftPM command; an empty declared file beside tests Ting cannot place is named | `review_k14_swift::*` |
