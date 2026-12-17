# New public-interface checks

| Check | Condition |
|---|---|
| cjin-batch, a_file_crossing_the_recording_limit_stays_whole | Keep 61 cases of an interleaved file together, moving the other file and its time estimate together. |
| cjin-batch, configured_cases_and_incomplete_file_reports_use_individual_launches | A missing group result forces isolated launches. Explicit isolation never launches a group. |
| cjin-batch, wall_during_a_retry_keeps_a_later_completed_file_with_its_own_id | Interrupt retries after one case with another file already complete. Associate both results and the pending case with their own IDs. |
| cjin-outcome, incomplete_duplicate_and_crashed_harnesses_cannot_answer | Accept a complete harness and reject a missing exit, duplicate name, inconsistent count or unexpected name. |
| cjin-evaluator, a_record_change_or_path_reorder_changes_only_the_affected_fingerprint | A linked metadata target, an installed RECORD or search order changes one fingerprint while an independent runner stays stable. |
| cjin-runner-contract, python_retains_both_verdicts_and_the_runtime_union and fake_keeps_group_results_in_request_order | Run the same check on pytest, the fake and the existing cargo_lists_and_runs_one_case fixture. Request failure before success. Require distinct outcomes, isolated error text and identical runtime inputs. |
| cjin-runner-contract, startup_probes_are_shared (extended) | Keep repository startup probes through a group and one environment reference, with no external site-packages content rows on a case. |
| cjin, a_version_only_python_registration_reopens_with_an_upgrade_notice | Explain the need for a new observation when only interpreter version was saved. |
| cjin, a_changed_fingerprint_reopens_every_case_of_only_that_runner | Refuse a tool-only change, keep the other runner answered, then run only the two affected tests after acknowledgement. |
| cjin-acceptance, the_file_union_reopens_both_cases_until_configured_separately (Python and Rust) | Show a divergence finding, select both readers on the first edit, then only the actual reader. Require a policy change to reopen both and subsequent edits to select only the reader. |
| cjin-acceptance, a_crashed_pytest_process_cannot_answer_for_its_peer | Terminate a grouped process before its result stream finishes. Require both isolated results and a clean proof. |
