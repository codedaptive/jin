# cjin-ting

The shared suite is in `cjin-ting-contract`.

| Public operation | Condition | Test |
| --- | --- | --- |
| `test_files` | Lists declared and path-only tests in order | `both_answer_the_same_questions` |
| `reach` | Combines changes, retains only uncertainty without a certain path, and handles unknown or empty changes | `both_answer_the_same_questions` |
| `passage` | An unknown route is indeterminate | `both_answer_the_same_questions` |
| `test_files` | A missing program names PATH and CJIN_CCTING | `missing_program_only_affects_remote_queries` |
| `test_files` | An old program names the minimum release | `old_version_names_the_required_release` |
| `test_files`, `reach` | An absent index names the initialization command | `uninitialized_repository_names_the_init_command` |
| `Note::stops, Reach::stops, remarks` | Only an incomplete index, a stale file, a cut-short answer or an unrun query stops; other notes are remarks | `only_an_incomplete_stale_cut_short_or_unrun_answer_stops` |
| `declared` | Says where each function or method named exactly so is declared, with its qualified name; a Ting that cannot answer says so | `both_answer_the_same_questions` |
| `declared_all` | Many names at once; by default one `declared` per name, kept to the folder asked | `both_answer_the_same_questions` |
