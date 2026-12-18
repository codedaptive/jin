# cjin-cases

Data. Runner declarations and test identifiers retain language-specific names.

| Public operation | Condition | Test |
|---|---|---|
| `TestCase::parse, file` | Cargo IDs require the named runner, root, kind, target and case. Integration targets map to their tests file and units to src. | `cargo_id_keeps_nested_root_kind_target_and_name` |
| `TestCase::parse, file` | Pytest keeps the entire node and identifies the file before the first double colon. | `pytest_keeps_parameterized_node` |
| `TestCase::parse, file` | Ruling 81: a Swift test of a whole target (`<folder>/::<swift id>`) keeps its node, and its file is the folder with its trailing `/`. | `swift_test_of_a_whole_target_keeps_its_folder_with_a_trailing_slash` |
| `RunnerConfig::lists` | A runner lists a test when the test's id parses for that runner (or the file has the runner's extension) and the test lies under the runner's roots. | `runner_lists_test` |
