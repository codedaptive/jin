# cjin-report

Data. Reports describe executed tests separately from cached answers.

| Public operation | Condition | Test |
|---|---|---|
| `Feedback::json, text` | A finding states its nature. Disabled recommendations remain null in JSON. | `feedback_names_its_nature_and_an_optional_recommendation` |
| `Report::json, text` | Output preserves the disputed flag, failure details, counts and exit code. | `report_distinguishes_ran_from_disputed_answers` |
| `finish::exit_code` | Tracer faults win over refusals. Either stops automatic batching. Ordinary failures wait for the last batch. | `tracer_faults_then_refusals_then_work_then_failures_then_success` |
| `finish::changed_files` | Shows the ten most common paths in count order with stable ties. | `changed_files_orders_by_count_then_name_and_limits_to_ten` |
| `Report::text, json` | The text says what ran, then what a receipt or stored result answered, then what did not run and why, then what was refused; the JSON carries `receipts`, `not_run` and `planned`. | `text_says_what_ran_then_what_was_answered_then_what_did_not_run_then_what_was_refused` |
