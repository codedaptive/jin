# cjin-report

Data. Reports describe executed tests separately from cached answers.

| Public operation | Condition | Test |
|---|---|---|
| `Report::text, json` (`Report.default_base`) | SPEC-jin 9.3, 13.1: the default-base sentence is the report's last line, or just before the tool fault's line when there is one; JSON `default_base` holds it or null. | `the_default_base_line_ends_the_report_and_sits_before_a_fault` |
| `Feedback::json, text` | A finding states its nature. Disabled recommendations remain null in JSON. | `feedback_names_its_nature_and_an_optional_recommendation` |
| `Report::json, text` | Output preserves the disputed flag, failure details, counts and exit code. | `report_distinguishes_ran_from_disputed_answers` |
| `Report::json` | SPEC-jin 9.6, 11.8, 12.2: a row whose result was not kept carries `not_kept` with reason `untracked` (a ran row, its real outcome, result_id null) or `changed` (a pending row, unproven) and the path from the repository's top folder; a row with no entry has no `not_kept` key. | `json_reports_why_a_run_was_not_kept` |
| `Report::json` | SPEC-jin 10.11: A shown test message is at most its last 50 lines and 16,384 bytes, in text and `--json` alike; when cut, one line before it says `N earlier lines (B bytes) not shown`; pass and unproven carry no JSON message. | `reports_bound_only_failure_messages_in_both_formats`, `bounds_the_display_suffix_by_lines_and_bytes` |
| `finish::exit_code` | 9.1, 14.6: a failure (exit 1) outranks a fault (exit 4), and both outrank tests left to run or not yet known (exit 5); a tracer fault never changes the exit, and exit 3 is never given. | `a_stop_then_a_fault_then_work_left_then_success_and_a_tracer_fault_changes_nothing` |
| `finish::changed_files` | Shows the ten most common paths in count order with stable ties. | `changed_files_orders_by_count_then_name_and_limits_to_ten` |
| `Report::text, json` | The text says what ran, then what a receipt or stored result answered, then what did not run and why, then what was refused; the JSON carries `receipts`, `not_run` and `planned`. | `text_says_what_ran_then_what_was_answered_then_what_did_not_run_then_what_was_refused` |
| `Report::text, json` | Ruling 68: a plan ends without a count it does not know, and its JSON inventory is null | `r68_a_plan_report_ends_without_a_count_it_does_not_know` |
| `Report::text, json` | A total that is not known (a listing failed) is never printed | `cjin-procedure: a_total_that_is_not_known_is_not_printed` |
| `Report::text` | Ruling 85: a run answered by a receipt counts the receipt's tests as answered in its last line, and says how many were by receipt | `cjin-acceptance: trial3::r85_a_run_held_by_a_receipt_counts_its_tests_as_answered` |
| `Report::text` | Trial 3, item 6: a plan with no size line ends saying nothing would run, never pointing at a size line; a plan line that runs nothing (no test, not yet known, cannot be known) starts `plan`, not `would run` | `cjin-acceptance: trial3::item_6_a_plan_with_no_size_line_does_not_point_at_one` |
| `Report::text, json`, `finish::exit_code` | 4.23: skipped tests are named together and counted separately from runs, never as failures. | `skips_are_named_once_and_not_failures` |
| `Report::text` (`Report.last_results`) | 4.9: a left-out test is named once with the path the folder does not hold, `left out <test>: this folder does not hold <path>`; when `last_results` holds the test's last stored outcome, the line ends `; last result: <outcome>`, for that test only. | `left_out_line_names_the_last_result_for_that_test_only` |
| `full_set`, `Report::text` (`Report.wide`, `wide_store`, `wide_ting`) | 7.8, 12.3: a wide run says `full set, Ting not used: <reason>` or `full set, store not used: <reason>` on its size line and last line; a run wide for both reasons says both, Ting's first. | `full_set_names_the_unavailable_source` |
