# cjin-launch

Pure logic over the Store and Runner interfaces: launching the selected tests, a file's tests together, and saving each
file's results as its run finishes.

| Public operation | Condition | Test |
|---|---|---|
| `Launch::run` | Ruling 73: a failure a grouped run reported is stored though the bound turns down the retry of a sibling before it | `a_reported_failure_is_kept_when_the_bound_stops_the_retries` |
