# cjin-ting-contract

The shared suite is in `cjin-ting-contract`.

| Public operation | Condition | Test |
| --- | --- | --- |
| `test_files` | Lists declared and path-only tests in order | `both_answer_the_same_questions` |
| `reach` | Combines changes, retains only uncertainty without a certain path, and handles unknown or empty changes | `both_answer_the_same_questions` |
| `passage` | An unknown route is indeterminate | `both_answer_the_same_questions` |
| `test_files` | A missing program names PATH and CJIN_CCTING | `missing_program_only_affects_remote_queries` |
| `test_files` | A version below 1.0.1 (compared by number) is too old and names the minimum release; a newer one answers. | `old_version_names_the_required_release` |
| `test_files`, `reach` | An absent index names the initialization command | `uninitialized_repository_names_the_init_command` |
