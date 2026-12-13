# cjin-cases

Data. Runner declarations and test identifiers retain language-specific names.

| Public operation | Condition | Test |
|---|---|---|
| `TestCase::parse, file` | Cargo IDs require the named runner, root, kind, target and case. Integration targets map to their tests file and units to src. | `cargo_id_keeps_nested_root_kind_target_and_name` |
| `TestCase::parse, file` | Pytest keeps the entire node and identifies the file before the first double colon. | `pytest_keeps_parameterized_node` |
