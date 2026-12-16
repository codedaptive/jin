# cjin-runner-cargo

Implementation. The shared suite in `cjin-runner-contract/tests/` covers `cjin-runner-cargo`, `cjin-runner-pytest`, `runner-fake`.

| Public operation | Condition | Test |
|---|---|---|
| `Runner::list, run` | An offline library runs one validated binary and a doctest through Procio. Compiled inputs are registered, ignored names excluded and unknown names rejected. | `cargo_lists_and_runs_one_case` |
| `Runner::run` | Checks the validated copy, arguments, environment and working directory for a binary and a doctest. An unseen program refuses both. | `cargo_lists_and_runs_one_case` |
| `Runner::list, run` | Python collects and runs a real node. Checks commands, version, unknown node and unseen program. | `pytest_lists_and_runs_one_node` |
| `Runner::list, run` | The stand-in lists and runs its case, rejects unknown ids and returns a refusal for an unseen reader. | `fake_lists_and_runs_one_case` |
| `Cargo::prebuild_cargo, Runner::list` | The build and the doctest listing select only the requested packages (`-p`, never `--workspace`; ruling 42). Reads both lists; a local dependency outside the worktree is a row only when declared under `outside`. | `each_root_selection_builds_its_own_packages_and_never_the_workspace` |
| `Runner::run` | Build inputs keep SDK aliases and linker order; a header edit changes the key; an undeclared file outside the worktree is no row. | `libraries::sdk_aliases_and_linker_process_order_preserve_rows_but_a_header_edit_changes_the_key` |
| `Cargo::run` | Stored build reads are judged by the settled-row rule: an older lock file or compiler never makes them stale. | `commands::build_inputs::a_settled_row_never_makes_stored_build_reads_stale` |
| `Runner::run` (build inputs) | A file declared under `outside` stays a build input even inside the target folder, under a pinned source or in Jin's state: a declaration wins over every exclusion. | (no test yet: needs a traced build reading a declared file in `target/`) |
| `Runner::list`, `Runner::run` (traced build) | A rustc wrapper (`RUSTC_WRAPPER`, `RUSTC_WORKSPACE_WRAPPER`, `CARGO_BUILD_RUSTC_WRAPPER`, such as sccache) is cleared for the traced build, so every compile is seen. | (no test yet: found by k4 part C on this repository) |
| `Cargo::run` | Ruling 69: what a test is built from (its harness's dep-info, its manifests) is its build group, never among what it read; a build folder holding the checkout is refused with its fix (ruling 67) | `each_root_selection_builds_its_own_packages_and_never_the_workspace`, `a_build_folder_holding_the_checkout_is_refused_with_its_fix` |
| `package_roots` | Ruling 67: a folder of packages is a root init and prove both accept | `cjin-acceptance: trial::item_4_a_folder_of_packages_is_a_root_init_and_prove_both_accept` |
| `Runner::list` (`place`) | Ruling 58: where a listed test is declared is asked of Ting, many names to a question; a test it cannot place makes the listing incomplete | `cjin-acceptance: review_k10::a_cargo_test_module_kept_by_path_is_placed_where_ting_says` |
| `Runner::run_file` | Ruling 73: a group that did not finish (an exit, a stop at its limit) keeps each failure libtest reported | `cjin-runner-contract: cargo_lists_and_runs_one_case` |
| `Runner::run` | Every compiler input of the harness and every product linked into it is what the test is built from; a file the test opened while it ran stays a read though compiled in | `cjin-runner-contract: cargo_lists_and_runs_one_case` |
| `prebuild_cargo` | A build folder another cjin holds is never waited for nor refused: this invocation builds in a folder of its own and says so | `cjin-acceptance: locking::*`, `concurrency::conflicting_writers_leave_a_dispute::rust` |
| `cargo_graph` | Ruling 79: what a test is built from is what the compiler read for each local package (dep-info, and the files a build script reruns for), never the rest of the package | `cjin-acceptance: review_k11::r79_a_package_readme_never_picks_its_tests` |
| `Runner::run` | A program the test starts is kept with what it is built from, never as a read; a failure libtest reported is kept though the run also started a new program | `review_k11::a_program_a_cargo_test_starts_is_what_it_is_built_from`, `review_k11::a_reported_failure_is_kept_when_the_run_started_a_new_program` (cjin-acceptance) |
| `Runner::list` | Ting's placements are kept for a later stored listing; a test is placed in the files its harness was compiled from (a module mounted from outside the package); ambiguous placements are refused, never scored | `cjin-acceptance: review_k11::item_1_tests_mounted_from_outside_the_package_or_made_from_a_table_are_placed` |
