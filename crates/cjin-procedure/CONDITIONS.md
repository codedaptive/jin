# cjin-procedure

The one procedure, over the Store, Ting, Repo and Runner interfaces. The tests drive it with `store-memory`,
`ting-fake`, `repo-fake` and a stand-in runner (`tests/stand_ins`); since they reach other zones' implementations they
are `rit`.

| Public operation | Condition | Test |
|---|---|---|
| `prove` | The tests the change reaches run; when every test of the level holds the receipt is written, with each file's hash. | `run_and_write` |
| `prove` | A receipt that matches the code is trusted and said: nothing below it runs. | `trust` |
| `prove` | Each zone goes from its lowest level up; a level's receipt relies on the one below it. | `descend` |
| `prove` | A level that does not hold writes no receipt and blocks every level above it, the repository's too; the output says which blocked which, after what ran. | `block` |
| `prove` | A zone with no changed file is not visited, and the count is given. | `untouched_zone_not_visited` |
| `prove` | A test with no stored result that the change does not reach is left alone; the receipt is still written. | `no_result_not_run` |
| `prove` | An undeclared test file (the runner lists tests in it, it declares nothing) the change reaches is refused (exit 3) with the line to add, before anything runs. | `undeclared_refused` |
| `prove` | Ting's incomplete answer is refused with its reason and the fix; another note is printed and the run goes on. | `ting_incomplete_refused` |
| `prove` | `full` visits every zone and the repository node and runs tests with no stored result; Ting's silence on interfaces is said once per run, and per test above the zones. | `full_run` |
| `prove` | `plan` says what would run and why, and runs and writes nothing. | `plan_runs_and_writes_nothing` |
| `answer_of` | A pass beside a failure or an error is disputed; no observation is no answer. | `run_and_write` |
| `prove` | A test refused for a reason whose inputs are unchanged is held, not run (exit 3); once they change it runs. | `a_refusal_holds_its_test_until_its_inputs_change` |
| `prove` | Ruling 30: only the zones the change touches are looked at: a bad declaration, an undeclared file or a reached test in another zone is not read, checked, listed or refused. | `r30_nothing_outside_the_scope_is_read_checked_or_refused` |
| `prove` | Ruling 31: a file Ting lists by its path alone, in which the runner lists no test, is no test file and refuses nothing. | `r31_a_path_guess_never_makes_a_test_file` |
| `prove` | Ruling 32: a stored result answers a test Ting reaches only when recorded at the current content of each changed file that reaches it, whatever it read; a read in another zone never makes it stale and is reported; the same code and the same failure is not run again. | `r32_tings_reach_alone_makes_a_result_stale_and_the_same_failure_is_not_run_again` |
| `prove` | Ruling 33: a test picked by its recorded reads alone runs by its own id; the other tests of its file keep their results. | `r33_a_test_picked_by_its_reads_runs_alone` |
| `prove` | Ruling 34: a receipt says whether it stands for every test; a full run trusts only one that does; a level with no test holds and says so; a test the runner gives no result for is never a pass. | `r34_a_receipt_says_what_it_stands_for_and_a_missing_result_is_never_a_pass` |
| `prove` | Ruling 35: a failure recorded for a test removes the receipts that stood on it and every one above; the next proof trusts none of them. | `r35_a_failure_removes_every_receipt_that_stood_on_it` |
| `prove` | Ruling 36: a declared level `levels` does not list is refused, naming the file and the listed words. | `r36_a_declared_level_not_listed_is_refused_in_scope` |
| `prove` | Ruling 37: `full` with a zone runs every test of that zone and nothing else. | `r37_a_full_run_of_one_zone` |
| `prove` | Ruling 38: `plan` lists, runs and writes nothing. | `r38_plan_lists_runs_and_writes_nothing` |
| `prove` | Ruling 19: a test inside a product file runs as a test of the lowest level of its file, with one feedback line per file on the cost and the fix; the exit is unchanged. | `r19_a_test_inside_a_product_file_runs_with_its_feedback_line` |
| `prove` | Ruling 20: the change is taken against a zone's receipt, so a commit made without proving still touches the zone. | `r20_a_commit_made_without_proving_still_touches_the_zone` |
| `prove` | A changed or reached test file declaring no level is listed whatever else was picked, so a lone one above the zones is refused, not passed by. | `a_lone_undeclared_test_above_the_zones_is_listed_and_refused_when_nothing_else_is_picked` |
| `prove` | Ruling 56 keeps to the scope: a full proof of one zone does not refuse an unplaced test outside it that its change does not reach. | `a_full_proof_of_one_zone_does_not_refuse_a_test_outside_it` |
| `prove` | The tests above the zones are collected as exactly the files the selection names, never their folders. | `the_tests_above_the_zones_are_collected_as_exactly_the_files_selected` |
| `prove` | A file is spared before listing only when every runner whose roots hold it has a current stored listing of it. | `one_runners_current_listing_does_not_stand_for_another_runners_stale_one` |
| `prove` (`plan`) | `--plan` spares a doubtful test as the run does, so its size is the run's. | `plan_spares_a_doubtful_test_as_the_run_does` |
| `prove` | Ruling 57: what a test is built from (its result's group) is never reported as a read outside its zone. | `r57_what_a_test_is_built_from_is_never_a_read_outside_its_zone` |
| `prove` | Ruling 59: what the runners say once about a run (an untraced Swift run, a build's cost) is among the findings. | `cjin-runner-contract: swift_lists_and_runs_xctest_and_swift_testing_untraced_by_exact_id` |
| `prove` | k9 review: a changed file the runner lists tests in, declaring no level, is refused whether or not Ting guessed it; a placement refusal keeps to the levels and zones asked for. | `a_changed_file_the_runner_lists_tests_in_is_judged_whatever_ting_guessed`, `a_placement_refusal_keeps_to_the_levels_asked_for` |
| `prove` | k9 review: the stored-failure query is limited by scope in the store's query (`unsettled_among`). | `the_stored_failure_query_asks_the_store_only_for_tests_the_scope_may_hold` |
| `prove` | k9 review: sparing before listing needs each source the run would list to have a current listing of its own; a count with a failed listing is not yet known. | `an_uncertain_reach_stays_uncertain_when_it_selects_a_test_above_the_zones`, `a_size_with_a_failed_listing_is_not_yet_known` |
| `prove` | Ruling 69: what a test is built from never picks it as a read, and a doubtful test built from a changed file is never spared. | `r69_what_a_test_is_built_from_never_picks_it_as_a_read`, `r69_a_doubtful_test_built_from_a_changed_file_is_not_spared` |
| `prove` | Ruling 74: a receipt whose node left out a listed test declaring no level is partial, and the output says how many; with none left out a full run's receipt is complete | `r74_a_receipt_with_undeclared_tests_left_out_is_partial`, `r74_a_full_run_with_nothing_left_out_is_complete` |
| `prove` | A changed declared outside file a test is built from breaks the receipt and picks the test, whatever was observed | `a_changed_outside_build_input_picks_the_tests_built_from_it` |
| `prove` | Ruling 69: a test whose stored result was built from a changed file is picked by its id (never as a read) | `cjin-acceptance: selection::deleted_source_names_the_stranded_test::rust` |
| `prove` | The stored-failure query covers a top-level Cargo package and, with the repository node, keeps to the zones proved and the files declared above the zones | `the_stored_failure_query_covers_a_top_level_cargo_package`, `the_stored_failure_query_keeps_to_the_scope_with_the_repository_node` |
| `prove` | A total that is not known (a listing failed) is never printed | `a_total_that_is_not_known_is_not_printed` |
| `prove` (run) | Ruling 73: the claims of a test reach the runs a partial result keeps | (no test of its own: covered by `cjin-launch: a_reported_failure_is_kept_when_the_bound_stops_the_retries`) |
| `prove` | Ruling 75: a test file whose only edit is its declaration line is not a new or changed test file; committing declarations selects nothing | `cjin-acceptance: trial2::item_3_committing_the_declarations_selects_nothing` |
| `prove` | Ruling 77: a Rust test module in a file of its own (`tests.rs`, `*_tests.rs`) declaring no level is refused with its line when the change reaches it, never run as product code; tests inside product code still run with ruling 19's feedback | `r77_a_test_module_file_with_no_declaration_is_refused_with_its_line`, `r77_tests_inside_product_code_still_run_with_the_feedback` |
| `prove --plan` | Ruling 78: a node and level the change reaches only through undeclared test files is not yet known, never "no test"; a root whose last listing failed for the files it holds now makes the plan refuse and say why | `r78_a_plan_reaching_an_undeclared_test_file_is_not_yet_known`, `r78_a_plan_refuses_a_root_whose_last_listing_failed` |
| `prove` | Ruling 79: only what a test's newest result was built from picks it; a folder's list of names in what it is built from picks it when a file there is added or removed | `r79_only_the_newest_result_decides_what_a_test_was_built_from`, `cjin-acceptance: review_k11::a_swift_source_added_to_a_target_picks_the_tests_built_from_it` |
| `prove` | A receipt's completeness is carried over only while every test the listing names now for the node is among its tests | `a_completeness_carried_over_is_rechecked_against_the_listing` |
| `prove` | k12 review: when no file changed against the base or any receipt, a stored failure, error or dispute that still answers for the code is checked before nothing is said to need proving | `a_stored_failure_is_checked_when_moving_the_base_leaves_no_difference_and_no_receipt` |
| `prove` | k12 review: a test picked by its own id that no listing names now, its file there and unchanged (a regenerated parameter), is refused with the fix, never dropped | `a_picked_test_no_listing_names_now_is_refused_not_dropped` |
| `prove`, `--plan`, `proven` | k12 review (ruling 78): a listing's failure is kept per target, and `cjin init` keeps its own, so a later listing of another target never clears it and a plan right after a failed `init` refuses | `a_listing_failure_is_kept_per_target`, `cjin-acceptance: review_k12::a_plan_right_after_init_failed_to_list_refuses` |
| `prove` | k12 review: a declaration that names another level is a change against a receipt: the lower level's receipt drops the file's tests and the higher one takes them | `cjin-acceptance: review_k12::a_declaration_moved_to_another_level_moves_its_tests_between_receipts` |
| `prove` | k12 review (ruling 75): only a declaration among the first lines, before any code, is exempt, every other byte the same; a declaration-like line inside a multiline string is a change | `cjin-acceptance: review_k12::a_declaration_like_line_inside_a_multiline_string_is_a_change` |
| `prove` | Ruling 81: a test Ting cannot place in a file belongs to its test target (`file_of` ends in `/`): picked when a file inside it is picked, reached or changed, at the level the target's declared test files share; with different levels or none it is left out and named and the receipt is partial; the count is said once with its cause | `r81_a_test_ting_cannot_place_runs_with_its_target_at_the_level_its_files_share`, `r81_a_test_whose_target_has_files_at_two_levels_is_left_out_and_named` |
| `prove` | Ruling 83: the ruling-75 check reads only the declared test files that differ, their earlier bytes in one git process | `cjin-acceptance: trial3::item_3_the_declaration_check_reads_the_changed_test_files_in_one_batch` |
| `prove`, `--plan` | Ruling 84: the refusal of an undeclared test file says the line goes on its first lines before any code, and, when the file holds `codechi:test` text Ting did not record, on which line | `cjin-acceptance: trial3::item_5_a_declaration_after_code_is_refused_with_its_line_number` |
| `prove --plan` | Ruling 18: a plan reaching an undeclared Rust test module file refuses with its line, as the proof does, and never says its tests would run | `cjin-acceptance: trial3::a_plan_reaching_an_undeclared_test_module_file_refuses_with_its_line` |
