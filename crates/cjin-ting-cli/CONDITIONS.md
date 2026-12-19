# cjin-ting-cli

The shared suite is in `cjin-ting-contract`.

| Public operation | Condition | Test |
| --- | --- | --- |
| `test_files` | Lists declared and path-only tests in order | `both_answer_the_same_questions` |
| `reach` | Combines changes, retains only uncertainty without a certain path, and handles unknown or empty changes | `both_answer_the_same_questions` |
| `passage` | An unknown route is indeterminate | `both_answer_the_same_questions` |
| `test_files` | A missing program names PATH and CJIN_CCTING | `missing_program_only_affects_remote_queries` |
| `test_files` | A version below 1.0.1 (compared by number) is too old and names the minimum release; a newer one answers. | `old_version_names_the_required_release` |
| `test_files`, `reach` | An absent index names the initialization command | `uninitialized_repository_names_the_init_command` |
| `reach`, `passage` | Empty changes and passage need no executable | `missing_program_only_affects_remote_queries` |
| `parse_tests` | Preserves declared words and absent levels | `listing_preserves_words_and_nulls` |
| `parse_reach` | Accepts omitted test levels and uncertainty | `optional_reach_fields_can_be_absent` |
| `parse_reach` | Keeps Ting's completeness reasons and stale files as Ting gave them; an unsettled read has no tests and its `cut-short` reason | `reasons_and_stale_files_are_kept_as_ting_gave_them` |
| `Note::stops, Reach::stops, remarks` | Only an incomplete index, a stale file, a cut-short answer or an unrun query stops; other notes are remarks | `only_an_incomplete_stale_cut_short_or_unrun_answer_stops` |
| `declared` | Answers from `ccting query --json`, keeping only functions and methods of exactly that name | `both_answer_the_same_questions` |
| `run` | A failed call whose stderr says nothing is indexed under a folder is TingError::NothingIndexedUnder with that folder, not a plain failure | `nothing_indexed_tests: nothing_indexed`, `a_folder_ting_has_not_indexed_is_named_as_such` |
| `run` | A Ting call that ends after the stop signal answers the stop and its answer is not used, whether it exited with success or failure and its output was read in the grace; the stop leaves the holder of an already exited call alive and names it once on the held-open line (SPEC-jin 10.10) | `a_ting_answer_read_after_the_stop_is_not_used`, `a_failed_ting_call_ending_after_the_stop_answers_the_stop` |
| `end_runs_on_stop`, `CliTing::drop` | After a stop, ends each running background sync and its descendants before returning; `end_runs_on_stop` returns how many Ting runs the stop ended (each sync still running and each started call it cut short or that ended after it, once; a call refused after the stop is not counted), and a second call returns zero; without a stop it returns zero and ends nothing (SPEC-jin 10.10) | `stop_ends_the_in_flight_call_and_the_background_sync_and_prevents_another`, `a_stop_ends_a_running_background_sync_before_the_ting_is_dropped`, `a_ting_answer_read_after_the_stop_is_not_used`, `a_failed_ting_call_ending_after_the_stop_answers_the_stop` |
| `check_fresh` | A stop that finds the background sync already exited leaves the process it left running and does not count the sync (SPEC-jin 10.10, 10.12) | `a_stop_leaves_the_holder_of_a_sync_that_had_already_exited` |
| `run` | A call still running at the invocation's deadline (`with_deadline`, `prove --within`) is stopped and says so | `cjin: the_bound_holds_through_a_ting_call_that_never_ends` |
| `run` | Ruling 61: a call that never reads its input, or that started other processes, ends at the bound with all of them | `r61_a_ting_call_that_never_reads_its_input_ends_at_the_bound`, `r61_a_ting_call_stopped_at_the_bound_takes_every_process_it_started_with_it` |
| `declared_all` | Where many names are declared, a grep question per hundred names, split again when Ting cuts an answer short | `cjin-acceptance: review_k10::a_cargo_test_module_kept_by_path_is_placed_where_ting_says` |
| `run` | A call that ends but leaves a process holding its output open does not hold Jin. Ting's held line names Ting's program and each holder by program and pid (SPEC-jin 10.12). | `a_ting_call_that_leaves_its_output_open_does_not_hold_jin` |
| `run` | Ruling 61, k13 review: once the deadline has passed no call is started at all | `r61_no_ting_call_is_started_once_the_bound_has_passed` |
