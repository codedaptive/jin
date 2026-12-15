# cjin-config

Pure logic. Parsing only uses the supplied text and diagnostic path.

| Public operation | Condition | Test |
|---|---|---|
| `config_from_text` | Cargo and pytest are accepted with the default feedback settings. | `accepts_known_kinds_with_defaults` |
| `config_from_text` | Legacy tables, unknown keys or runners and invalid TOML report the path. | `rejects_old_unknown_and_malformed_config` |
| `config_from_text` | A root written as a table carries its level; a level of more than one word is refused. | `a_root_written_as_a_table_carries_its_level` |
| `at_level` | Only the roots of the level are kept; a level no root has is refused. | `at_level_keeps_only_the_roots_of_that_level` |
| `at_level` | A root with no level is refused by name. | `at_level_refuses_a_root_with_no_level_and_names_it` |
