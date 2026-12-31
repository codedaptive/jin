# cjin-runner-pytest

Implementation. The shared suite in `cjin-runner-contract/tests/` covers `cjin-runner-cargo`, `cjin-runner-pytest`, `runner-fake`.

| Public operation | Condition | Test |
|---|---|---|
| `Runner::list, run` | An offline library runs one validated binary and a doctest through Procio. Compiled inputs are registered, ignored names excluded and unknown names rejected. | `cargo_lists_and_runs_one_case` |
| `Runner::run` | Checks the validated copy, arguments, environment and working directory for a binary and a doctest. An unseen program refuses both. | `cargo_lists_and_runs_one_case` |
| `Runner::list, run` | Python collects and runs a real node. Checks commands, version, unknown node and unseen program. | `pytest_lists_and_runs_one_node` |
| `Runner::list, run` | The stand-in lists and runs its case, rejects unknown ids and returns a refusal for an unseen reader. | `fake_lists_and_runs_one_case` |
| `packages` | A namespace package whose code lies only in nested folders without `__init__.py` is found at the top | `a_namespace_package_whose_code_is_only_in_nested_folders_is_found` |
| `Runner::run_file` | Ruling 73: a run that ends before every test is reported keeps each failure pytest reported, written as it happened | `cjin-runner-contract: python_keeps_a_reported_failure_when_the_run_ends_early` |
| `Runner::run` | A run of one test gives that test's own report, never another id's or the summary's count: a result for an id not asked for keeps nothing | `cjin-runner-contract: a_single_pytest_result_is_the_asked_tests_own_never_another_ids_or_a_count` |
| `Runner::run_file` | Ruling 73: a failure pytest reported is kept beside a result for an id not asked for; the other test runs again alone | `cjin-runner-contract: a_reported_pytest_failure_is_kept_beside_a_result_for_an_id_not_asked_for` |
| `Runner::run, run_file` | A failed call is a failure though its teardown then raises, its assertion kept in the output | `cjin-runner-contract: python::k13::an_assertion_that_fails_before_a_teardown_error_*` |
| `Runner::run_file` | Ruling 73: a failure kept from a run whose scans are incomplete keeps the rows the tracer saw and says its scans were incomplete; the other tests run again alone | `cjin-runner-contract: a_failure_kept_from_incomplete_scans_keeps_what_the_tracer_saw_it_read` |
| `stored_file` | Only a Python node with a nonempty file before the first `::` gives a stored file. | `stored_file_takes_only_a_nonempty_python_node_file` |
| `Runner::list, list_collected` | Picked files excluded by root collection rules are never listed. Only a counted listing with valid reports can keep nodes alongside collection errors. | `pytest_listing::list_obeys_pytest_collection_rules_for_root_and_picked_files`, `pytest_listing::list_collected_keeps_good_tests_and_reports_broken_files`, `collection_parses_pytest_output` |
