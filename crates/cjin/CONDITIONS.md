# cjin

Program. The binary exports no Rust API. `prove --level` runs the one procedure (`cjin-procedure`) over this
repository's store, Ting (`ccting`), git and runners; `proven --level` is its step 1 alone. The executable tests check
the CLI's flags and tool faults (exit 4, ending with `tool fault: <reason>; slower path: <...>`); the procedure's rules are tested in `cjin-procedure` and end to end in `cjin-acceptance`.

| Public operation | Condition | Test |
|---|---|---|
| every cjin verb | Ctrl-C, SIGTERM or SIGHUP ends what runs and exits 5. A stopped run saves no result and is not a fault. An earlier stop or fault takes precedence over exit 5. A second signal kills at once (SPEC 10.10). | `a_stop_signal_ends_the_run_and_exits_5`, `a_second_signal_kills_what_runs_and_exits_5` |
| `cjin` | Help succeeds. | `version_and_help_identify_the_cargo_release` |
| `cjin prove --level` | A missing level word exits 4 (`usage`) and explains the flag. | `level_without_a_word_is_a_usage_fault` |
| `cjin prove --base` | A missing revision exits 4 (`usage`) and explains the flag; `--base --plan` runs nothing. | `base_without_a_revision_is_a_usage_fault_and_runs_nothing` |
| `cjin prove --base` | prove gives the Cargo and Swift runners the commit `--base` resolves to (not under `--plan`), so a second folder at the same base starts from that commit's test build cache, and the run says which cache it started from (SPEC 11.10). | `prove_shares_test_builds_between_folders_at_the_resolved_base` |
| `cjin prove, proven, show` | `prove` and `proven` need `--level`; `--full` needs `--because` and the reverse; `--zone` needs a name; `show` takes no flag. Violations exit 4 (`usage`). | `prove_needs_a_level_and_full_needs_a_reason`, `proven_needs_a_level_and_show_takes_no_flag` |
| `cjin prove, proven` | A `jin.toml` that does not parse is exit 4 in JSON. | `plain_config_error_is_json_exit_four_for_prove_and_proven` |
| `cjin prove, proven` | A level `jin.toml` does not list exits 4 (`unknown-level`) before anything runs. | `an_unlisted_level_is_an_unknown_level_fault_before_anything_runs` |
| `cjin prove, proven --zone` | A zone `jin.toml` does not declare exits 4 (`usage`). | `an_undeclared_zone_is_a_usage_fault` |
| `cjin forget` | Judges every registration of the test that matches the tree together, reading only that test's history; clears an error or a dispute, keeps a pass or a plain failure and exits 3. | `forget::forget_judges_every_matching_registration_together_and_clears_only_an_error_or_a_dispute` |
| every cjin verb | A program left holding its output open after it exited is said once, on standard error, after the verb (SPEC 10.12). | `held_open_said_says_the_held_line_once` |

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
| `prove --within` | Ruling 72: the first file of a call is launched whatever its stored durations; a later one that does not fit is held back (exit 5); the bound is in force before the roots are found | `r72_the_first_file_is_launched_whatever_it_needs_and_a_later_one_is_held_back`, `the_bound_holds_while_the_roots_are_found` |
| `prove` | If git finds no merge-base with the upstream, exits 4 (`git`) with the fix. | `a_failed_merge_base_with_an_upstream_is_a_git_fault` |
| `tests-for` | Missing levels warn and use the defaults; `--level` keeps to that level and below. An unlisted level exits 4 (`unknown-level`). | `tests_for_respects_the_levels` |
| `init` | A root whose build fails is a stop: init exits 1 with the build's errors and writes nothing (no jin.toml, runner table, levels line or zone). A listing that ends on a named fault (tool-missing, listing-timeout) ends init on that fault; `listing-incomplete` (exit 4) is only for a listing that finished but is not whole, when nothing more specific was met. | `init_listed::a_test_build_that_fails_stops_init_with_its_errors_and_writes_nothing`, `init_listed::a_missing_test_tool_ends_init_on_tool_missing_and_keeps_no_listing`, `cjin-acceptance: trial2::items_4_5_a_swift_package_with_no_jin_toml_and_a_failed_build`, `cjin-acceptance: trial::item_1_a_test_target_that_does_not_build_stops_init` |
| `init` | A runner root the folder leaves out (sparse checkout) is not listed: init names it once (`RUNNER:ROOT was not listed: this folder leaves it out; run init in a checkout that holds it to list it`), exits 0, is never `listing-incomplete`, and the jin.toml it writes (from a jin.toml with runner tables and no zones) keeps the runner roots a full checkout of the same commit keeps. | `init_listed::a_sparse_init_names_a_left_out_root_once_and_keeps_it_in_jin_toml` |
| `prove` | A Cargo runner root the folder leaves out (sparse checkout) is never a `no-package` fault: only the roots the folder holds are resolved to packages, the left-out root reaches the procedure as written, and it is named once, by the procedure's rule 4.9 line (`RUNNER:ROOT was not listed: this folder leaves it out, so its tests are left out of NODE LEVEL, ...`); the exit follows the tests the folder holds. | `prove_left_out_root::a_sparse_prove_names_a_left_out_cargo_root_once_with_cores_line_and_exits_0` |
| `init` | Drafting zones in a folder that leaves out a cargo runner root (sparse checkout), init names the left-out manifest's folder once (`PATH is left out by this folder, so init cannot tell whether a zone belongs to it; run init in a checkout that holds it`), exits 0 and drafts every other zone a full checkout of the same commit drafts. | `init_listed::a_sparse_init_names_a_left_out_package_it_drafts_no_zone_for_and_drafts_the_rest` |
| `init` | Drafting zones for a present workspace at `.` whose member the folder leaves out (members `crates/*`), init names that member's folder once with the same line, exits 0 and drafts every other zone a full checkout drafts. | `init_listed::a_sparse_init_names_a_left_out_member_of_a_present_workspace_and_drafts_the_rest` |
| `init` | Drafting zones in a folder that leaves out a swift runner root, init names the folder of its `Package.swift` once with the same line and exits 0. | `init_listed::a_sparse_init_names_a_left_out_swift_root` |
| `init --undeclared` | Ruling 70 (trial 2): each measuring pass has one ceiling of Ting calls, said before that pass's first measuring call, and keeps to it; a question is one call, its filter file-name patterns; only the tests whose level depends on it are counted, the zones in at most 8 classes | `cjin-acceptance: trial2::item_1_init_undeclared_states_a_ceiling_of_ting_calls_and_keeps_to_it` |
| `init`, every verb | With no jin.toml, the template shown is the runner tables found at the top of the repository (a swift package gets a swift table), never a Cargo root that is not there | `cjin-acceptance: trial2::items_4_5_a_swift_package_with_no_jin_toml_and_a_failed_build` |
| `init --undeclared`, `new-test` | Ruling 84: each says the declaration goes on the first lines of the file, before any code | `cjin-acceptance: trial3::item_5_a_declaration_after_code_is_refused_with_its_line_number` |
| `init` | Keeps each root's listing outcome in Jin's store, except a listing that ended in a tool fault, which init names and ends on (a tool that is not installed is `tool-missing`); a plan right after that init exits 0 and says the root's tests are not yet known. A told or bound stop keeps no listing. | `cjin-acceptance: review_k12::a_plan_right_after_init_failed_to_list_names_that_root`, `init_failures_tests::*`, `init_remembered_tests::*`, `init_stop_tests::*` |
