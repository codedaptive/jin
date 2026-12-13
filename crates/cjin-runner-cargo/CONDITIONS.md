# cjin-runner-cargo

Implementation. The shared suite in `cjin-runner-contract/tests/` covers `cjin-runner-cargo`, `cjin-runner-pytest`, `runner-fake`.

| Public operation | Condition | Test |
|---|---|---|
| `Runner::list, run` | Lists one Cargo target with registration rows, then runs the exact case through a scripted trace. | `cargo_lists_and_runs_one_case` |
| `Runner::list, run` | Lists the Python node and returns the selected case's outcome and inputs. | `pytest_lists_and_runs_one_node` |
| `Runner::list, run` | The stand-in returns its declared case, inputs and outcome. | `fake_lists_and_runs_one_case` |
| `Cargo::new, prebuild_cargo, workspace_meta` | A fresh adapter builds its configured target and shares identical workspace metadata across lookups. | `cargo_lists_and_runs_one_case` |
