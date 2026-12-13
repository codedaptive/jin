# cjin-report

Data. Reports describe executed tests separately from cached answers.

| Public operation | Condition | Test |
|---|---|---|
| `Feedback::json, text` | A deep finding carries a warning. Disabled recommendations remain null in JSON. | `deep_warning_and_optional_recommendation` |
| `Report::json, text` | Output preserves the disputed flag, failure details, counts and exit code. | `report_distinguishes_ran_from_disputed_answers` |
