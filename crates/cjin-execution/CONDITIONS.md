# cjin-execution

Logic. Runs prepared commands through the tracer and decides whether an observation can be recorded.

| Public operation | Condition | Test |
|---|---|---|
| `execute`, `verdict` | When Jin ends a traced run, the bounded error names whichever end came first on one clock: the told stop (`told_to_stop(<case id>)`) or the bound (`stopped_at_bound(<case id>)`). The test is left to run, never counted as a fault (SPEC-jin 10.5, 10.10, 10.3). | `execute_preserves_worktree_reads_for_refused_and_untracked_runs`, `verdict_reasons`, `a_run_is_ended_by_whichever_end_came_first`, `a_stop_told_during_a_single_case_ends_it`, `a_stop_told_after_the_bound_passed_leaves_the_run_ended_by_the_bound` |
| `execute` | No program starts once a told stop or the bound has come. The bounded error is `Refused` or `Bound`, whichever came first (SPEC-jin 15.3, 15.4). | `stopped_trace_is_returned_only_for_multiple_cases`, `cjin-runner-contract: pytest_run_bound_then_stop`, `pytest_run_stop_bound_ahead`, `pytest_run_stop_then_bound_passed` |
| `execute`, `stop_error` | A start that never started (refused, or a start fault met at or after the bound) says `stop_text(<stop>, <case id>)` with no "after N s"; only a run that started and was cut says `stopped_at_bound` (SPEC-jin 15.3, 10.5). A told stop with a start fault met at or after the deadline gives `NeverStarted` with the stop `Ended` and the fault kept. | `execute::tests`, `stop_error_tests` |
| `begin, execute` | A build input edited after the start invalidates the result. | `edit_after_begin_refuses_the_result` |
| `execute` | Losing events or changing a member of a listed directory refuses the run. | `lost_event_or_changed_directory_member_refuses_recording` |
| `execute` | Opening an untracked worktree file refuses the run. | `untracked_open_refuses_recording` |
| `execute` | Unknown program inputs widen the build group to every tracked file and ancestor listing including the repository top. Only a kept result notifies the runner, once per program. Known inputs do not widen coverage (SPEC-jin 11.5, 12.2). | `unknown_inputs_keep_the_result_and_cover_every_tracked_file` |
| `execute` | A file the test opened while it ran stays a direct read though it is also in its group (ruling 69). | `a_file_read_while_running_stays_a_read_though_compiled_in` |
| `execute` | Only protected utilities on the inert list become outside rows. Other reasons and readers refuse. | `only_protected_inert_programs_are_registered_unseen` |
| `execute` | A run of several tests stopped at its limit keeps all it printed, so its runner keeps the failures it reported (ruling 73); a file opened while running stays a read though also compiled in | `cjin-runner-contract: cargo_lists_and_runs_one_case` |
