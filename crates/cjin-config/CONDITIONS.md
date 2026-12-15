# cjin-config

Pure logic. Parsing only uses the supplied text and diagnostic path. `levels` lists the level words lowest first; `[[zone]]` tables name each zone and the paths it holds.

| Public operation | Condition | Test |
|---|---|---|
| `config_from_text` | Cargo and pytest are accepted with the default feedback settings. | `accepts_known_kinds_with_defaults` |
| `config_from_text` | Legacy tables, unknown keys or runners and invalid TOML report the path. | `rejects_old_unknown_and_malformed_config` |
| `config_from_text` | A root written as a table carries its level; a level of more than one word is refused. | `a_root_written_as_a_table_carries_its_level` |
| `config_from_text` | A root's level must be one of `levels`; `levels` holds distinct words of lowercase letters, digits and hyphens. | `a_root_level_must_be_a_listed_word_and_levels_are_distinct_words` |
| `config_from_text` | Zones have one-word distinct names and plain relative paths; no path is held by two zones, the same or nested. | `zones_are_named_and_hold_distinct_plain_paths` |
| `config_from_text` | This repository's own `jin.toml` is valid and declares its levels and zones. | `this_repositorys_jin_toml_is_valid_with_levels_and_zones` |
| `at_level` | The roots of the level and of every level listed before it are kept; a word `levels` does not list, or a level no root reaches, is refused. | `at_level_keeps_the_roots_of_that_level_and_the_levels_below_it` |
| `at_level` | A root with no level is refused by name. | `at_level_refuses_a_root_with_no_level_and_names_it` |
