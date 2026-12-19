# cjin-runner

Interface. The shared suite in `cjin-runner-contract/tests/` covers `cjin-runner-cargo`, `cjin-runner-pytest`, `runner-fake`.

| Public operation | Condition | Test |
|---|---|---|
| `Runner::ting_not_ready` | The first Ting error a runner met in this invocation, or none; the default is none (SPEC-jin 7.7). | `cjin-runner-cargo: place_keeps_answers_stops_and_returns_first_ting_error`, `cjin-runner-swift: place_listed_keeps_first_ting_error_and_lists_unanswered_targets_whole` |
| `Runner::list, run` | An offline library runs one validated binary and a doctest through Procio. Compiled inputs are registered, ignored names excluded and unknown names rejected. | `cargo_lists_and_runs_one_case` |
| `Runner::run` | Checks the validated copy, arguments, environment and working directory for a binary and a doctest. An unseen program refuses both. | `cargo_lists_and_runs_one_case` |
| `Runner::list, run` | Python collects and runs a real node. Checks commands, version, unknown node and unseen program. | `pytest_lists_and_runs_one_node` |
| `Runner::list, run` | The stand-in lists and runs its case, rejects unknown ids and returns a refusal for an unseen reader. | `fake_lists_and_runs_one_case` |
| `past_limit` | A test whose own time passed the 30 s limit is its error though its file's run finished | `cjin-runner-contract: a_test_past_its_own_limit_is_its_error_though_its_files_run_finished` |
| `past_limit` | Ruling 73: the limit never takes a failure the tool reported: a slow test that failed stays failed, a slow one that passed is its error | `a_slow_test_that_failed_stays_failed_and_one_that_passed_is_its_error` |
| `wait_watched`, `Waited::Told` | SPEC-jin 10.10: once `stop_due` holds (2 s after the first stop request, at once after a second), the wait ends the child's tree, counts the run ended and answers `Told` | `stop_watched` |
| `run_bounded`, `run_bounded_merged`, `Ended::output` | SPEC-jin 10.10 and 9.1: a command ended by a stop request or not started because of one has `stopped` set and its output answers `told_to_stop`; one stopped by its deadline before the signal keeps its fault | `stop_bounded_output`, `output_reports_exit_or_stop` |
| `runs_ended`, `note_run_end`, `stop_due`, `STOP_GRACE` | SPEC-jin 10.10: re-exported from procio; `runs_ended` counts each run watched by procio or by `wait_watched` that ended after the first stop request; a command waited on through `wait_stoppable` (`run_bounded`, `run_bounded_merged`) is not counted | `stop_watched` |
| `run_bounded`, `wait_stoppable`, `bound_invocation` | An untraced command ends by the invocation's one deadline, and says the bound stopped it | `cjin: the_bound_holds_through_a_ting_call_that_never_ends` |
| `run_bounded`, `wait_stoppable`, `own_group`, `stop_tree` | Ruling 61: at the bound an untraced command is stopped with every process it started, nothing added to the bound | `r61_a_command_stopped_at_the_bound_takes_every_process_it_started_with_it` |
| `wait_stoppable`, `WaitEnd` | SPEC-jin 10.10: a wait on a child ends when it exits, when Jin is told to stop, or at the caller's deadline; on a stop or the deadline the child's tree is ended first, with every process it started, one that left its group and was orphaned included | `wait_on_reports_exit_stop_deadline_and_error`, `wait_stoppable_ends_an_orphan_that_left_the_process_group` |
| `run_bounded`, `build_limit` | The bound has no one-second floor: once it has passed no command starts | `a_command_after_the_bound_gets_no_second_more` |
| `Pipes`, `run_bounded`, `run_bounded_merged`, `take_held_open_line` | SPEC-jin 10.12: reading a command's output is bounded once it has ended; a process it left holding the pipes never holds Jin and is not stopped; the run is marked held, and the line naming each held program and the processes holding its output, with their pids, where the system tells which, is said once | `held_pipes_are_reported_without_stopping_the_holder` |
| `run_bounded_merged` | Ruling 61, k13 review: a command whose output and error are read as one (Cargo's doctest listing) is never started once the bound has passed | `r61_a_merged_command_is_never_started_once_the_bound_has_passed` |
| `Runner::stored_file_of` | Only a stored file is returned, without starting a program. | `cjin-runner-contract: stored_file_of_starts_no_program` |
| `Runner::list, list_collected` | A partial inventory keeps runnable tests and reports each broken file separately. A complete listing remains pending. | `pytest_listing::list_obeys_pytest_collection_rules_for_root_and_picked_files`, `pytest_listing::list_collected_keeps_good_tests_and_reports_broken_files` |
