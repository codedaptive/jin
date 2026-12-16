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
