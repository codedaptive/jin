# cjin-ting-cli

The shared suite is in `cjin-ting-contract`.

| Public operation | Condition | Test |
| --- | --- | --- |
| `test_files` | Lists declared and path-only tests in order | `both_answer_the_same_questions` |
| `reach` | Combines changes, retains only uncertainty without a certain path, and handles unknown or empty changes | `both_answer_the_same_questions` |
| `passage` | An unknown route is indeterminate | `both_answer_the_same_questions` |
| `test_files` | A missing program names PATH and CJIN_CCTING | `missing_program_only_affects_remote_queries` |
| `test_files` | A version below 1.0.1 (compared by number) is too old and names the minimum release; a newer one answers. | `old_version_names_the_required_release` |
| `test_files`, `reach` | An absent index names the initialization command | `uninitialized_repository_names_the_init_command` |
| `reach`, `passage` | Empty changes and passage need no executable | `missing_program_only_affects_remote_queries` |
| `parse_tests` | Preserves declared words and absent levels | `listing_preserves_words_and_nulls` |
| `parse_reach` | Keeps test levels (including absent levels), uncertainty, completeness reasons and stale files as Ting gave them | `reach_answers` |
| `parse_reach` | An answer missing `affectedTests` or `completeness.complete`, or naming a field Jin reads in `notReadInTime`, is not ready. Jin reports Ting's `cut-short`, `not-run` or `incomplete-index` reason when present, otherwise the affected fields | `reach_answers` |
| `parse_reach` | A `notReadInTime` value other than an array of strings, or a read field of the wrong type, is a state Jin does not know; an answer that is not JSON is plain text | `reach_answers` |
| `Note::stops, Reach::stops, remarks` | Only an incomplete index, a stale file, a cut-short answer or an unrun query stops; other notes are remarks | `only_an_incomplete_stale_cut_short_or_unrun_answer_stops` |
| `declared` | Answers from `ccting query --json`, keeping only functions and methods of exactly that name | `both_answer_the_same_questions` |
| `run` | A call still running at the invocation's deadline (`with_deadline`, `prove --within`) is stopped and says so | `cjin: the_bound_holds_through_a_ting_call_that_never_ends` |
| `run` | Ruling 61: a call that never reads its input, or that started other processes, ends at the bound with all of them | `r61_a_ting_call_that_never_reads_its_input_ends_at_the_bound`, `r61_a_ting_call_stopped_at_the_bound_takes_every_process_it_started_with_it` |
| `declared_all` | Where many names are declared, a grep question per hundred names, split again when Ting cuts an answer short | `cjin-acceptance: review_k10::a_cargo_test_module_kept_by_path_is_placed_where_ting_says` |
| `declared_all`, `mentioned_all` | `ccting grep` gives no sign of a stale or unindexed file: a file not yet indexed is left out of its answer. The start-of-run `ccting status` readiness ask covers them (SPEC-jin 7.7): any pending change makes Ting not ready | `readiness_and_later_questions_report_not_ready` (row `stale`) |
| `run` | A call that ends but leaves a process holding its output open does not hold Jin | `a_ting_call_that_leaves_its_output_open_does_not_hold_jin` |
| `run` | Ruling 61, k13 review: once the deadline has passed no call is started at all | `r61_no_ting_call_is_started_once_the_bound_has_passed` |
