# cjin

Program. The binary exports no Rust API. `prove --level` runs the one procedure (`cjin-procedure`) over this
repository's store, Ting (`ccting`), git and runners; `proven --level` is its step 1 alone. The executable tests check
the CLI's flags and refusals; the procedure's rules are tested in `cjin-procedure` and end to end in `cjin-acceptance`.

| Public operation | Condition | Test |
|---|---|---|
| cjin, every verb | SPEC 10.10: Ctrl-C, SIGTERM or SIGHUP ends what runs, keeps no result from a stopped run and exits 5 whatever the verb; a run the stop ended is never a fault; a fault or stop before the signal outranks 5; a second signal kills at once | `signals_stop_runs_without_saving_results`, `second_signal_cuts_short_the_grace_period` |
| `cjin` | Help succeeds. | `version_and_help_identify_the_cargo_release` |
| `cjin prove --level` | A missing level word exits 3 and explains the flag. | `level_without_a_word_is_refused` |
| `cjin prove --base` | A missing revision exits 3 and explains the flag; `--base --plan` is that refusal and runs nothing. | `base_without_a_revision_is_refused_and_runs_nothing` |
| `cjin prove, proven, show` | `prove` and `proven` need `--level`; `--full` needs `--because` and the reverse; `--zone` needs a name; `show` takes no flag. | `prove_needs_a_level_and_full_needs_a_reason`, `proven_needs_a_level_and_show_takes_no_flag` |
| `cjin prove, proven` | A `jin.toml` that does not parse is exit 4 in JSON. | `plain_config_error_is_json_exit_four_for_prove_and_proven` |
| `cjin prove, proven` | A level `jin.toml` does not list is refused (exit 3) before anything runs. | `an_unlisted_level_is_refused_before_anything_runs` |
| `cjin prove, proven --zone` | A zone `jin.toml` does not declare is refused. | `an_undeclared_zone_is_refused` |
| `cjin forget` | Judges every registration of the test that matches the tree together, reading only that test's history; clears an error or a dispute, keeps a pass or a plain failure and exits 3. | `forget::forget_judges_every_matching_registration_together_and_clears_only_an_error_or_a_dispute` |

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
| `load_config` | Ruling 67: Jin 1's form is refused with the steps to move it; ruling 63: no levels is refused with the line | `r67_a_jin_1_file_is_refused_with_the_steps_and_r63_no_levels_with_the_line` |
| `prove --within` | Ruling 61: a first bounded proof with no stored durations runs its tests; the bound has nothing added | `r61_a_first_bounded_proof_with_no_stored_durations_runs_its_tests`, `the_bound_holds_through_a_ting_call_that_never_ends` |
| `init` | Rulings 62 to 65: see the trial cases | `cjin-acceptance: trial::*` |
| `init` | Ruling 70: Ting is asked in batches (a number of questions that grows with the logarithm of the largest zone, never one per test file); the number of test files measured is said first and progress at least every 30 s; a Cargo package is listed from an untraced build of its test targets alone | `r70_init_asks_ting_in_batches_and_says_what_it_measures` |
| `init` | Ruling 71: a missing jin.toml is written with the runner tables found at the top; runner tables that exist are never changed | `r71_init_writes_the_runner_tables_it_detects_and_never_changes_existing_ones` |
| `prove --within` | Ruling 72: the first file of a call is launched whatever its stored durations; a later one that does not fit is held back (exit 5); the bound is in force before the roots are found | `r72_the_first_file_is_launched_whatever_it_needs_and_a_later_one_is_held_back`, `the_bound_holds_while_the_roots_are_found` |
| `prove` | With an upstream git finds no merge-base with, the default base is refused with the fix | `a_failed_merge_base_with_an_upstream_is_refused` |
| `tests-for` | Reads jin.toml as every verb does (no levels refused); `--level` keeps to that level and below | `tests_for_respects_the_levels` |
| `init` | Ruling 76: a refused init writes nothing (no jin.toml, runner table, levels line or zone) | `cjin-acceptance: trial2::items_4_5_a_swift_package_with_no_jin_toml_and_a_failed_build` |
| `init --undeclared` | Ruling 70 (trial 2): the Ting calls after listing have a ceiling said before the first; a question is one call, its filter file-name patterns; only the tests whose level depends on it are counted, the zones in at most 3 classes | `cjin-acceptance: trial2::item_1_init_undeclared_states_a_ceiling_of_ting_calls_and_keeps_to_it` |
| `init`, every verb | With no jin.toml, the template shown is the runner tables found at the top of the repository (a swift package gets a swift table), never a Cargo root that is not there | `cjin-acceptance: trial2::items_4_5_a_swift_package_with_no_jin_toml_and_a_failed_build` |
| `init --undeclared`, `new-test` | Ruling 84: each says the declaration goes on the first lines of the file, before any code | `cjin-acceptance: trial3::item_5_a_declaration_after_code_is_refused_with_its_line_number` |
| `init` | Ruling 78: init keeps each root's listing outcome in Jin's store, so a plan right after a failed listing refuses | `cjin-acceptance: review_k12::a_plan_right_after_init_failed_to_list_refuses` |
