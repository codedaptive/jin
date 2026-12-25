# cjin-ting-contract

The shared suite is in `cjin-ting-contract`.

| Public operation | Condition | Test |
| --- | --- | --- |
| `test_files` | Lists declared and path-only tests in order | `tests/contract.rs::both_answer_the_same_questions` |
| `reach` | Combines changes, retains only uncertainty without a certain path, and handles unknown or empty changes | `tests/contract.rs::both_answer_the_same_questions` |
| `passage` | An unknown route is indeterminate | `tests/contract.rs::both_answer_the_same_questions` |
| `test_files` | A missing program names PATH and CJIN_CCTING | `tests/contract.rs::readiness_and_later_questions_report_not_ready` |
| `test_files` | A version below 1.0.1 (compared by number) is too old and names the minimum release; a newer one answers. | `tests/contract.rs::readiness_and_later_questions_report_not_ready` |
| `test_files`, `reach` | An absent index names the initialization command | `tests/contract.rs::readiness_and_later_questions_report_not_ready` |
| `test_listing`, `test_files` | `CliTing` and `WithStale` list stale paths beside the files but return files alone from `test_files`. For an incomplete answer with a fully named stale reason, `CliTing` returns the paths from `test_listing` and `Incomplete` from `test_files`. `Unready` returns its reason. | `tests/contract.rs::test_listing_hands_stale_files_up_without_changing_test_files` |
| `declared`, `declared_all`, `mentioned_all` | A cut placement is unplaced per name and the other names are placed, on `CliTing`, `Fake` and `WithStale`; `Unready` returns its reason whole. | `tests/contract.rs::a_cut_placement_is_unplaced_and_the_rest_placed`, `tests/contract.rs::later_failures_and_cut_short_are_not_ready` |
| `check_fresh`, `await_ready` | A sync followed by a reindex recommendation gives one index and no second sync, on `CliTing`, `Fake` and `WithStale`. | `tests/contract.rs::a_sync_then_a_reindex_gives_one_index_and_no_second_sync` |
| `check_fresh` | With a past deadline `CliTing` asks no checkpoint, starts no sync and answers `stale: not asked: the call's deadline had passed`; `Fake` and `WithStale` answer ready. | `tests/contract.rs::check_fresh_with_a_past_deadline_does_not_ask_checkpoint` |
