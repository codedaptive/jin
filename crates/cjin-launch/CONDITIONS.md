# cjin-launch

Pure logic over the Store and Runner interfaces: launching the selected tests, a file's tests together, and saving each
file's results as its run finishes.

| Public operation | Condition | Test |
|---|---|---|
| `Launch::run` | Returns the stop’s kind (`Refused`, `Ended`, `Bound`) as `RunFault::Stopped`; a fault wins | `tests/stop_kind.rs` |
| `Launch::run` | Ruling 73: a failure a grouped run reported is stored though the bound turns down the retry of a sibling before it | `a_reported_failure_is_kept_when_the_bound_stops_the_retries` |
| `Launch::run` | Ruling 73: a failure a grouped run reported is stored though the retry of a test before it stops every launch | `a_reported_failure_is_kept_after_a_fatal_retry_before_it` |
