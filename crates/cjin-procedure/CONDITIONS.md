# cjin-procedure

The one procedure, over the Store, Ting, Repo and Runner interfaces. The tests drive it with `store-memory`,
`ting-fake`, `repo-fake` and `runner-fake` (`tests/stand_ins`).

| Public operation | Condition | Test |
|---|---|---|
| `prove` | The tests the change reaches run; when every test of the level holds the receipt is written, with each file's hash. | `run_and_write` |
| `prove` | A receipt that matches the code is trusted and said: nothing below it runs. | `trust` |
| `prove` | Each zone goes from its lowest level up; a level's receipt relies on the one below it. | `descend` |
| `prove` | A level that does not hold writes no receipt and blocks every level above it, the repository's too; the output says which blocked which, after what ran. | `block` |
| `prove` | A zone with no changed file is not visited, and the count is given. | `untouched_zone_not_visited` |
| `prove` | A test with no stored result that the change does not reach is left alone; the receipt is still written. | `no_result_not_run` |
| `prove` | An undeclared test file the change reaches is refused (exit 3) with the line to add; nothing runs. | `undeclared_refused` |
| `prove` | Ting's incomplete answer is refused with its reason and the fix; another note is printed and the run goes on. | `ting_incomplete_refused` |
| `prove` | `full` visits every zone and the repository node and runs tests with no stored result; Ting's silence on interfaces is said once per run, and per test above the zones. | `full_run` |
| `prove` | `plan` says what would run and why, and runs and writes nothing. | `plan_runs_and_writes_nothing` |
| `answer_of` | A pass beside a failure or an error is disputed; no observation is no answer. | `run_and_write` |
| `prove` | A test refused for a reason whose inputs are unchanged is held, not run (exit 3); once they change it runs. | `a_refusal_holds_its_test_until_its_inputs_change` |
