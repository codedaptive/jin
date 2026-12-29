# cjin

Program. The binary exports no Rust API. `prove --level` runs the one procedure (`cjin-procedure`) over this
repository's store, Ting (`ccting`), git and runners; `proven --level` is its step 1 alone. The executable tests check
the CLI's flags and tool faults (exit 4; on standard error the last line is `cjin: tool fault: <reason>; slower path: <...>`, and the lines above it print bare, SPEC 13.1); the procedure's rules are tested in `cjin-procedure` and end to end in `cjin-acceptance`. Every tool fault a call met is appended, one JSON line each, to `~/.local/state/code-chi/tool-faults.log` (`HOME`, or `USERPROFILE` on Windows): `time` (UTC), `tool`, `version`, `reason`, `folder` and `minutes_lost`, each line at most 2048 bytes (SPEC 13.5).

| Public operation | Condition | Test |
|---|---|---|
| every cjin verb | Ctrl-C, SIGTERM or SIGHUP ends what runs and exits 5. A stopped run saves no result and is not a fault. An earlier stop or fault takes precedence over exit 5. A second signal kills at once (SPEC 10.10). | `a_stop_signal_ends_the_run_and_exits_5`, `a_second_signal_kills_what_runs_and_exits_5` |
| `cjin` | `--version`, `-V`, `version` and `--help` print `cjin <version> (<build>)` first: the release id when the build carries one, else `exe-` and 24 hex of the running executable's digest, else `unread`; `--help` then prints the usage. | `version_and_help_identify_the_cargo_release` |
| `cjin` under `CJIN_RUSTC_ROUTE` | With `CJIN_RUSTC_ROUTE` set, cjin runs no verb: it routes the call through `cjin_runner_cargo::route_rustc` before any signal setup and exits with its code; the routed program's standard output and error pass through unchanged and cjin adds nothing (SPEC 11.10). | `rustc_route::the_route_runs_the_named_program_and_exits_with_its_code` |
| `cjin` under `CJIN_RUSTC_ROUTE` | If a signal kills the routed program, cjin exits 1. | `rustc_route::a_routed_program_killed_by_a_signal_exits_1` |
| `cjin` under `CJIN_RUSTC_ROUTE` | When the route is a symlink, cjin runs rustc directly for a source inside the route and through the caller's wrapper for a source outside it (SPEC 11.10). | `rustc_route::a_source_under_the_route_reached_through_a_symlink_goes_to_rustc_and_one_outside_to_the_callers_wrapper` |
| `cjin` under `CJIN_RUSTC_ROUTE` | On Windows, cjin passes through a routed `.cmd` program's exit code, standard output and standard error without passing `CJIN_RUSTC_ROUTE` to the program. | `rustc_route_windows::the_route_runs_a_cmd_stand_in_and_exits_with_its_code` |
| `cjin prove --level` | An unusable newer store runs nothing, including under `--full`, and exits 4 without changing the store (SPEC 7.8). | `store_not_ready::newer_store_runs_nothing`, `store_not_ready::newer_store_runs_nothing_even_for_full` |
| `cjin prove --level` | A store failure after launch prevents later launches and keeps no receipt or invocation (SPEC 7.8). | `store_not_ready::failed_save_stops_later_launches_and_keeps_no_receipt` |
| `cjin prove --within` | A failed save after a bound says finished work is not kept and exits 4 (SPEC 7.8). | `store_not_ready::failed_save_after_bound_says_finished_work_is_not_kept` |
| `cjin prove --level` | A failed invocation save after results were saved reports the failure and exits 4 (SPEC 7.8). | `store_not_ready::failed_invocation_save_after_results_were_saved_is_not_silent` |
| `cjin prove --level` | A found failure exits 1 when the invocation save fails, while reporting the store fault and that results were not kept (SPEC 7.8). | `store_not_ready::a_found_failure_takes_precedence_over_a_failed_invocation_save` |
| `cjin show, tests-for, proven, prove --plan, forget` | An unusable newer store exits 4 and names the reason once without changing the store (SPEC 7.8, 9.28, 12.3). | `json::unusable_store::show`, `json::unusable_store::tests_for`, `json::unusable_store::proven`, `json::unusable_store::prove_plan`, `json::unusable_store::forget` |
| `cjin prove --level` | A missing level word exits 4 (`usage`) and explains the flag. | `level_without_a_word_is_a_usage_fault` |
| `cjin prove --base` | A missing revision exits 4 (`usage`) and explains the flag; `--base --plan` runs nothing. | `base_without_a_revision_is_a_usage_fault_and_runs_nothing` |
| `cjin prove --base` | A given `--base` that names no commit exits 4 (`usage`), said once, and runs nothing; under `--plan` it is still resolved and gives the same usage. The default base is resolved under `--plan` as it is for a run; a default base git cannot give is the tool fault `git` (SPEC 13.1, 15.13). | `bad_base::prove_with_a_base_naming_no_commit_is_a_usage_fault` |
| `cjin prove --base` | prove gives the Cargo and Swift runners the commit `--base` resolves to (under `--plan` too; `proven` and `tests-for` give none), so a second folder at the same base starts from that commit's test build cache, and the run says which cache it started from (SPEC 11.10). A default base git cannot resolve exits 4 (`git`); a given `--base` that names no commit is usage. | `base_cache::prove_shares_cargo_test_builds_between_folders_at_the_resolved_base`, `base_cache::prove_shares_swift_test_builds_between_folders_at_the_resolved_base` |
| `cjin prove, prove --plan, init` | In a repository with no commit yet (an unborn HEAD), the call ends as the tool fault `no-commit` when it opens the repository, exit 4, before a base is resolved or anything is written; no test runs and the state folder gets neither a store nor a folder (SPEC 12.1, 13.1). | `bad_base::prove_in_a_repository_without_a_commit_is_no_commit_and_a_head_naming_a_tree_is_git`, `no_commit::init_without_a_head_commit_is_no_commit` |
| `cjin proven --level` | In a repository with no commit yet, every node asked for is named not proven by its receipt line and the call exits 1; no store is opened and no folder made (SPEC 9.7, 12.1, ADR 0300). | `no_commit::proven_without_a_head_commit_does_not_open_the_store` |
| `cjin forget` | In a repository with no commit yet, forget prints `<test> has no result on this tree; nothing to forget.` and exits 0; no store is opened and no folder made (SPEC 9.27, 12.1). | `no_commit::forget_without_a_head_commit_has_nothing_to_forget` |
| `cjin prove, proven, show` | `prove` and `proven` need `--level`; `--full` needs `--because` and the reverse; `--zone` needs a name; `show` takes no flag and at most one result id. Violations exit 4 (`usage`). | `prove_needs_a_level_and_full_needs_a_reason`, `proven_needs_a_level_and_show_takes_no_flag` |
| `cjin show <result id>` | Prints the output Jin stored with that result as the store keeps it; a skip says the test did not run; a damaged record is named missing with its test and reason, exit 0; an id the store does not hold exits 4 (`usage`); a store Jin cannot use exits 4 (`store-not-ready`) (SPEC 9.28). | `show_by_id::show_by_id_answers_each_kind_of_record`, `show_by_id::show_rejects_a_second_word` |
| `cjin prove, proven` | A `jin.toml` that does not parse is exit 4 in JSON. | `plain_config_error_is_json_exit_four_for_prove_and_proven` |
| `cjin prove, proven` | A level `jin.toml` does not list exits 4 (`unknown-level`) before anything runs. | `an_unlisted_level_is_an_unknown_level_fault_before_anything_runs` |
| `cjin prove, proven --zone` | A zone `jin.toml` does not declare exits 4 (`usage`). | `an_undeclared_zone_is_a_usage_fault` |
| `cjin forget` | Judges every registration of the test that matches the tree together, reading only that test's history; clears an error or a dispute, keeps a pass or a plain failure and exits 3. | `forget::forget_judges_every_matching_registration_together_and_clears_only_an_error_or_a_dispute` |
| `cjin forget` | A failed write keeps the observations and reports `store-not-ready`, exit 4 (SPEC 9.27). | `store_not_ready::failed_forget_write_leaves_observations_unchanged` |
| every cjin verb | A program left holding its output open after it exited is said once, bare, on standard error, before the stop line, any earlier fault, the default-base line and the `cjin:` fault line (SPEC 10.12, 13.1, 13.2). | `held_open_said_says_the_held_line_once`, `command_ending_formats_each_exit` |
| every cjin verb | Each tool fault a call met is appended to the tool fault log as one JSON line (SPEC 13.5). | `tool_fault_log::tool_faults_are_logged_for_the_whole_call` |

## J4 crate map

File counts include Rust sources, build scripts and test files. The test count is the number of test cases defined here.
A zero in an adapter or stand-in means the shared suite exercises it. Each crate links to the condition and test names.

| Crate | Kind | Rust files | Tests |
|---|---|---:|---:|
| [cjin](../cjin/CONDITIONS.md) | Program | 18 | 1 |
| [cjin-cases](../cjin-cases/CONDITIONS.md) | Data | 4 | 2 |
| [cjin-config](../cjin-config/CONDITIONS.md) | Pure logic | 5 | 8 |
| [cjin-diff](../cjin-diff/CONDITIONS.md) | Pure logic | 2 | 3 |
| [cjin-discovery](../cjin-discovery/CONDITIONS.md) | Logic | 2 | 4 |
| [cjin-evaluator](../cjin-evaluator/CONDITIONS.md) | Implementation | 12 | 16 |
| [cjin-execution](../cjin-execution/CONDITIONS.md) | Logic | 3 | 5 |
| [cjin-feedback](../cjin-feedback/CONDITIONS.md) | Pure logic | 2 | 4 |
| [cjin-outcome](../cjin-outcome/CONDITIONS.md) | Pure logic | 2 | 2 |
| [cjin-procedure](../cjin-procedure/CONDITIONS.md) | Logic | 13 | 11 |
| [cjin-receipt](../cjin-receipt/CONDITIONS.md) | Pure logic | 6 | 2 |
| [cjin-nodes](../cjin-nodes/CONDITIONS.md) | Pure logic | 6 | 5 |
| [cjin-repo](../cjin-repo/CONDITIONS.md) | Interface | 2 | 0 |
| [cjin-repo-contract](../cjin-repo-contract/CONDITIONS.md) | Development contract | 1 | 2 |
| [cjin-repo-git](../cjin-repo-git/CONDITIONS.md) | Implementation | 3 | 2 |
| [cjin-report](../cjin-report/CONDITIONS.md) | Pure logic | 3 | 4 |
| [cjin-rows](../cjin-rows/CONDITIONS.md) | Interface | 4 | 5 |
| [cjin-runner](../cjin-runner/CONDITIONS.md) | Interface | 1 | 0 |
| [cjin-runner-cargo](../cjin-runner-cargo/CONDITIONS.md) | Implementation | 12 | 1 |
| [cjin-runner-contract](../cjin-runner-contract/CONDITIONS.md) | Development contract | 3 | 3 |
| [cjin-runner-pytest](../cjin-runner-pytest/CONDITIONS.md) | Implementation | 1 | 0 |
| [cjin-store](../cjin-store/CONDITIONS.md) | Interface | 2 | 0 |
| [cjin-store-contract](../cjin-store-contract/CONDITIONS.md) | Development contract | 5 | 19 |
| [cjin-store-db](../cjin-store-db/CONDITIONS.md) | Implementation | 14 | 3 |
| [cjin-ting](../cjin-ting/CONDITIONS.md) | Interface | 6 | 0 |
| [cjin-ting-cli](../cjin-ting-cli/CONDITIONS.md) | Implementation | 8 | 2 |
| [cjin-ting-contract](../cjin-ting-contract/CONDITIONS.md) | Development contract | 1 | 4 |
| [cjin-tracer](../cjin-tracer/CONDITIONS.md) | Interface | 1 | 0 |
| [cjin-tracer-contract](../cjin-tracer-contract/CONDITIONS.md) | Development contract | 1 | 2 |
| [cjin-tracer-procio](../cjin-tracer-procio/CONDITIONS.md) | Implementation | 1 | 0 |
| [cjin-tree](../cjin-tree/CONDITIONS.md) | Data | 2 | 1 |
| [repo-fake](../repo-fake/CONDITIONS.md) | Development stand-in | 1 | 0 |
| [runner-fake](../runner-fake/CONDITIONS.md) | Development stand-in | 1 | 0 |
| [store-memory](../store-memory/CONDITIONS.md) | Development stand-in | 4 | 0 |
| [ting-fake](../ting-fake/CONDITIONS.md) | Development stand-in | 2 | 0 |
| [tracer-fake](../tracer-fake/CONDITIONS.md) | Development stand-in | 1 | 0 |

## Hardened programs on macOS

The build script signs the test programs before tracing begins. The JSON tests in `runtime_drive` launch them
by name, full path and interpreter line. They check the recorded original, unchanged installed bytes, answer
reuse and replacement at the same size and modification time. The refusal cases check the program name and
cause, no registration and EPERM from the launch. They cover a blocked cache, a still-hardened or altered
image, entitlements and both forms of location-dependent load commands.
| `--help` | Ruling 67: every verb answers `--help`; `cjin --help` names every verb and option | `r67_every_verb_explains_itself` |
| `load_config` | Jin 1’s form exits 4 (`old-config`) with migration steps. Missing levels warn on stderr with `lists no levels` and `levels = ["zut", "zit", "rit"]`; the verb continues with those defaults. | `old_config_needs_migration_but_missing_levels_default_with_a_warning` |
| `prove --within` | Ruling 61: a first bounded proof with no stored durations runs its tests; the bound has nothing added | `r61_a_first_bounded_proof_with_no_stored_durations_runs_its_tests`, `the_bound_holds_through_a_ting_call_that_never_ends` |
| `init` | Rulings 62 to 65: see the trial cases | `cjin-acceptance: trial::*` |
| `init` | Ruling 70: Ting is asked in batches (a number of questions that grows with the logarithm of the largest zone, never one per test file); the number of test files measured is said first and progress at least every 30 s; a Cargo package is listed from an untraced build of its test targets alone | `r70_init_asks_ting_in_batches_and_says_what_it_measures` |
| `init` | Ruling 71: a missing jin.toml is written with the runner tables found at the top; runner tables that exist are never changed | `r71_init_writes_the_runner_tables_it_detects_and_never_changes_existing_ones` |
| `prove --within` | Ruling 72: the first file of a call is launched whatever its stored durations; a later one that does not fit is held back (exit 5); the bound is in force before the roots are found | `the_first_file_is_launched_whatever_it_needs_and_a_later_one_is_held_back`, `the_bound_holds_while_the_roots_are_found` |
| `prove` | If git finds no merge-base with the upstream, exits 4 (`git`) with the fix. | `a_failed_merge_base_with_an_upstream_is_a_git_fault` |
| `tests-for` | Missing levels warn and use the defaults; `--level` keeps to that level and below. An unlisted level exits 4 (`unknown-level`). | `tests_for_respects_the_levels` |
| `init` | A listing that ends in a tool fault exits 4. Init writes no jin.toml, runner table, levels line or zone and saves no failed listing for that root in the store. It ends on the first named fault met (such as `tool-missing`), with the other failed roots named before it. A short count (`listing-incomplete`) ends it with init's slower path. A cargo or swift build or listing step that fails for a cause Jin cannot name is a stop: exit 1, with the tool's own lines; one that ends as a named tool fault ends init as that fault (exit 4). A swift listing that ends well but names a test whose module no test target holds is the one fault-less `listing-incomplete` left: exit 4, with init's slower path. A failed pytest collection that writes a `CJIN_ENV` line Jin cannot read is a stop: exit 1, with the runner's own error lines, and no jin.toml, runner table, levels line or zone written (SPEC 9.1, 9.13, 11.6). | `init_listing_fault::init_lists_every_fault_with_first_fault_last_and_its_reason`, `init_listing_fault::init_ends_a_short_count_with_its_init_slower_path`, `init_listing_fault::init_ends_as_a_failed_listing_when_a_failed_collection_writes_an_unreadable_env_line`, `init::init_stops_with_exit_1_when_a_roots_tests_do_not_build` |
| `init` | Each root whose listing was not kept is named by its line, and after those lines how each such listing that met a tool fault ended (its cause, then its fault line), among init's findings; that ending is never a listing fault and never ends init. A tracer fault on any root is a finding, named once beside the uncollected lines, never the ending. Init's findings print as `finding: <line>`: first in a plain init's report, on standard error under --undeclared, and before the ending when init ends on a fault; progress lines and --undeclared's last line keep `cjin init: `. | `unkept_named_tests::unkept_named_lists_unique_lines_in_order`, `init_unkept_root::init_names_a_root_whose_listing_changed_during_collection`, `init_findings_tests::places_init_findings`, `init_store_fault_findings::init_keeps_uncollected_finding_when_listing_store_write_fails` |
| `init --undeclared` | Ruling 70 (trial 2): each measuring pass has one ceiling of Ting calls, said before that pass's first measuring call, and keeps to it; a question is one call, its filter file-name patterns; only the tests whose level depends on it are counted, the zones in at most 8 classes | `cjin-acceptance: trial2::item_1_init_undeclared_states_a_ceiling_of_ting_calls_and_keeps_to_it` |
| `init`, every verb | With no jin.toml, the template shown is the runner tables found at the top of the repository (a swift package gets a swift table), never a Cargo root that is not there | `cjin-acceptance: trial2::items_4_5_a_swift_package_with_no_jin_toml_and_a_failed_build` |
| `init --undeclared`, `new-test` | Ruling 84: each says the declaration goes on the first lines of the file, before any code | `cjin-acceptance: trial3::item_5_a_declaration_after_code_is_named_with_its_line_number` |
| `init` | A plan right after init failed to list a root's tests exits 0, says it is not yet known how many tests it would run, and does not mention the last listing. | `cjin-acceptance: review_k12::a_plan_right_after_init_failed_to_list_names_that_root` |
| `init` | init keeps a failed listing only when discovery saw its reads (`Refused.seen`) and its runner is not swift, as the procedure does (SPEC 11.6, ADR 0303, 0306). Like `prove`, `init` saves a failed pytest listing with its reads in the store through `save_failed_inventory`. `init` never stores a good inventory. | `init_kept_tests::init_kept_retains_only_visited_non_cargo_non_faulted_listings`, `init_listing_fault::init_keeps_a_failed_listing_with_its_reads_in_the_store`, `init_listed_head_tests::remember_copies_only_failed_inventories_from_the_listing_store` |
| `init` | When the read that copies a failed listing's inventories fails because the call's reading time is spent, init ends as tool fault `store-not-ready`, exit 4, `store not ready, nothing run: <reason>`. It reads every kept listing before writing, so a failed copy read keeps no listing and no inventory from that call (SPEC 12.3). | `init_listed_head_tests::remember_keeps_nothing_when_the_copy_read_fails` |
| `prove` | A full run that ends before its size line says `full run: <because>` once, as a finding, in the text and in `--json`, tool-fault endings included; a run whose size line was said does not repeat it (SPEC 5.5, 11.6, 13.2). | `problem_report_tests::full_run_reason_is_said_once_in_text_and_json`, `ended_feedback_tests::ended_feedback`, `finish_proof_tests::a_full_run_ended_before_its_size_line_names_its_reason` |
| `prove` | On a tool-fault ending, the ran feedback prints before the ending lines, in `--json`'s finding order, and is stored when the store can take it; an unusable store stores nothing (SPEC 11.6, 12.5, 13.2). | `problem_report_tests::tool_fault_text_keeps_feedback_before_ending`, `problem_report_tests::exit_4_text_lists_findings_in_json_order_before_the_ending`, `ended_feedback_tests::ended_feedback`, `finish_proof_tests::finish_proof_with_a_store_cause_keeps_ran_feedback` |
