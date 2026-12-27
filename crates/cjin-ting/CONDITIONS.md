# cjin-ting

The shared suite is in `cjin-ting-contract`.

| Public operation | Condition | Test |
| --- | --- | --- |
| `test_files` | Lists declared and path-only tests in order | `cjin-ting-contract/tests/contract.rs::both_answer_the_same_questions` |
| `reach` | Combines changes, retains only uncertainty without a certain path, and handles unknown or empty changes | `cjin-ting-contract/tests/contract.rs::both_answer_the_same_questions` |
| `passage` | An unknown route is indeterminate | `cjin-ting-contract/tests/contract.rs::both_answer_the_same_questions` |
| `test_files` | A missing program names PATH and CJIN_CCTING | `cjin-ting-contract/tests/contract.rs::readiness_and_later_questions_report_not_ready` |
| `test_files` | An old program names the minimum release | `cjin-ting-contract/tests/contract.rs::readiness_and_later_questions_report_not_ready` |
| `test_files`, `reach` | An absent index names the initialization command | `cjin-ting-contract/tests/contract.rs::readiness_and_later_questions_report_not_ready` |
| `Note::stops, Reach::stops, remarks` | Only an incomplete index, a stale file, a cut-short answer or an unrun query stops; other notes are remarks | `cjin-ting-contract/tests/contract.rs::only_an_incomplete_stale_cut_short_or_unrun_answer_stops` |
| `declared_all` | Asks for many names under one path and takes the ask's end (the end the caller passes), by which the answer is due. The default answers an empty list with an empty map and any other list with an error saying this Ting cannot say where a function is declared. Unproven on Windows: its one test needs a real ccting with a private state folder, and which variables ccting reads for its state on Windows is not known. | `cjin-ting-cli/tests/zit/declared_nested.rs::declared_all_places_nested_tests_in_mounted_files` |
| `TestFile::new` | Keeps the supplied path and leaves the level unset. | `src/test_file/new_tests.rs::new_carries_only_the_path` |
| `Ting::await_ready` | The default calls `ready` once. `CliTing` can wait for a queued build until the deadline. | `cjin-ting-contract/tests/contract.rs::default_fake_is_ready`, `cjin-ting-cli/tests/zit/await_ready_late.rs::a_queued_layer_build_is_waited_out_then_ready` |
| `Ting::test_listing` | Returns files and the stale paths for the caller to judge. The default returns `test_files` with no stale paths or passes its error through. | `cjin-ting-contract/tests/contract.rs::both_answer_the_same_questions`, `cjin-ting-contract/tests/contract.rs::test_listing_hands_stale_files_up_without_changing_test_files` |
| `stale_names` | Reads paths from pending and counted stale reasons. An empty name, a shortened list ending in “+N more” or fewer distinct paths than the count gives `None`. | `src/stale_names_tests.rs::stale_names_rows` |
| `NotReady::Stopped` with `StopKind::Bound` | Ting was stopped at the call's `--within` bound; the same command asks again. | `src/not_ready_tests.rs::display`, `src/from_error_tests.rs::from_error`, `src/ting_error_tests.rs::fmt` |
| `From<NotReady> for TingError` | Keeps a bound stop as `TingError::NotReady(NotReady::Stopped(StopKind::Bound, text, said))`, with the last state Ting gave (`said`) kept for core's wait line; only a told stop becomes `TingError::Stopped(StopKind::Told, text)`, and its `said` is not kept. So every Ting call gives a bound cut in the shape `await_ready` gives (SPEC-jin 7.7 One wait). | `src/from_not_ready_tests.rs::from`, `cjin-ting-cli/tests/bound.rs::bound_cut_has_one_not_ready_shape_across_ting_calls` |
