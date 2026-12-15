# cjin-runner-cargo

Implementation. The shared suite in `cjin-runner-contract/tests/` covers `cjin-runner-cargo`, `cjin-runner-pytest`, `runner-fake`.

| Public operation | Condition | Test |
|---|---|---|
| `Runner::list, run` | An offline library runs one validated binary and a doctest through Procio. Compiled inputs are registered, ignored names excluded and unknown names rejected. | `cargo_lists_and_runs_one_case` |
| `Runner::run` | Checks the validated copy, arguments, environment and working directory for a binary and a doctest. An unseen program refuses both. | `cargo_lists_and_runs_one_case` |
| `Runner::list, run` | Python collects and runs a real node. Checks commands, version, unknown node and unseen program. | `pytest_lists_and_runs_one_node` |
| `Runner::list, run` | The stand-in lists and runs its case, rejects unknown ids and returns a refusal for an unseen reader. | `fake_lists_and_runs_one_case` |
| `Cargo::prebuild_cargo, Runner::list` | The build selects the workspace; the doctest listing selects only the requested packages (`-p`, never `--workspace`). Reads both lists; a local dependency outside the worktree is a row only when declared under `outside`. | `different_root_selections_build_the_same_workspace_and_list_the_requested_tests` |
| `Runner::run` | Build inputs keep SDK aliases and linker order; a header edit changes the key; an undeclared file outside the worktree is no row. | `libraries::sdk_aliases_and_linker_process_order_preserve_rows_but_a_header_edit_changes_the_key` |
| `Cargo::run` | Stored build reads are judged by the settled-row rule: an older lock file or compiler never makes them stale. | `commands::build_inputs::a_settled_row_never_makes_stored_build_reads_stale` |
| `Runner::run` (build inputs) | A file declared under `outside` stays a build input even inside the target folder, under a pinned source or in Jin's state: a declaration wins over every exclusion. | (no test yet: needs a traced build reading a declared file in `target/`) |
| `Runner::list`, `Runner::run` (traced build) | A rustc wrapper (`RUSTC_WRAPPER`, `RUSTC_WORKSPACE_WRAPPER`, `CARGO_BUILD_RUSTC_WRAPPER`, such as sccache) is cleared for the traced build, so every compile is seen. | (no test yet: found by k4 part C on this repository) |
