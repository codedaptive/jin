# cjin-outcome

Pure logic. A successful status alone cannot establish a pass.

| Public operation | Condition | Test |
|---|---|---|
| `cargo_outcome` | Requires one test with the exact name and a matching status and count. | `cargo_requires_exact_name_count_and_exit` |
| `pytest_outcome` | Exactly one pass or failure must agree with the exit status. Skips and ambiguous counts are errors. | `pytest_requires_one_consistent_verdict` |
