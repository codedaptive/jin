# cjin-runner-contract

Development contract. This test-only package exports no library API. The shared suite in `cjin-runner-contract/tests/` covers `cjin-runner-cargo`, `cjin-runner-pytest`, `cjin-runner-swift`, `runner-fake`.

| Public operation | Condition | Test |
|---|---|---|
| `Runner::list, run` | An offline library runs one validated binary and a doctest through Procio. Compiled inputs are registered, ignored names excluded and unknown names rejected. | `cargo_lists_and_runs_one_case` |
| `Runner::run` | Checks the validated copy, arguments, environment and working directory for a binary and a doctest. An unseen program refuses both. | `cargo_lists_and_runs_one_case` |
| `Runner::list, run` | Python collects and runs a real node. Checks commands, version, unknown node and unseen program. | `pytest_lists_and_runs_one_node` |
| `Runner::list, run` | The stand-in lists and runs its case, rejects unknown ids and returns a refusal for an unseen reader. | `fake_lists_and_runs_one_case` |
| `Runner::list, run` | Swift, untraced (ruling 59), lists an XCTest class (one test declared in an extension), a Swift Testing function and a parameterised one, each placed by Ting (ruling 58), and runs each by exact id; checks the covered sources, an unknown id, the mixed-verdict group (`check_group`), the build's jobs and scratch folder, and that nothing is traced. A test Ting cannot place refuses the listing. | `swift_lists_and_runs_xctest_and_swift_testing_untraced_by_exact_id`, `a_listed_test_ting_cannot_place_refuses_the_listing_naming_it` |
| `Runner::run_file` | A pytest test whose own time passes 30 s is its error though its file's run finished. | `a_test_past_its_own_limit_is_its_error_though_its_files_run_finished` |
