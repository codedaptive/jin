# cjin-report

Data. Reports describe executed tests separately from cached answers.

| Public operation | Condition | Test |
|---|---|---|
| `Feedback::json, text` | A finding states its nature. Disabled recommendations remain null in JSON. | `feedback_names_its_nature_and_an_optional_recommendation` |
| `Report::json, text` | Output preserves the disputed flag, failure details, counts and exit code. | `report_distinguishes_ran_from_disputed_answers` |
| `finish::exit_code` | Tracer faults win over refusals, refusals over failures, and a failure or a refusal over tests left to run (exit 5, ruling 49). | `tracer_faults_then_refusals_then_failures_then_work_left_then_success` |
| `finish::changed_files` | Shows the ten most common paths in count order with stable ties. | `changed_files_orders_by_count_then_name_and_limits_to_ten` |
| `Report::text, json` | The text says what ran, then what a receipt or stored result answered, then what did not run and why, then what was refused; the JSON carries `receipts`, `not_run` and `planned`. | `text_says_what_ran_then_what_was_answered_then_what_did_not_run_then_what_was_refused` |
| `Report::text, json` | Ruling 68: a plan ends without a count it does not know, and its JSON inventory is null | `r68_a_plan_report_ends_without_a_count_it_does_not_know` |
| `Report::text, json` | A total that is not known (a listing failed) is never printed | `cjin-procedure: a_total_that_is_not_known_is_not_printed` |
