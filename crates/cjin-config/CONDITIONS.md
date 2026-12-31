# cjin-config

Pure logic. Parsing only uses the supplied text and diagnostic path. `levels` lists the level words lowest first; `[[zone]]` tables name each zone and the paths it holds. A test's level comes only from its file's declaration (`codechi:test <level>`), never from `jin.toml`.

| Public operation | Condition | Test |
|---|---|---|
| `config_from_text` | Cargo and pytest are accepted with the default feedback settings. | `accepts_known_kinds_with_defaults` |
| `config_from_text` | Legacy tables, unknown keys or runners and invalid TOML report the path. | `rejects_old_unknown_and_malformed_config` |
| `config_from_text` | A root is a folder alone; a root written with a level is refused. | `a_root_is_a_folder_alone_and_a_level_on_it_is_refused` |
| `config_from_text` | `levels` holds distinct words of lowercase letters, digits and hyphens. | `levels_are_distinct_words` |
| `config_from_text` | Zones have one-word distinct names and plain relative paths; no path is held by two zones, the same or nested. | `zones_are_named_and_hold_distinct_plain_paths` |
| `config_from_text` | This repository's `jin.toml` files are valid and declare their levels and zones. | `this_repositorys_jin_toml_files_are_valid_with_levels_and_zones` |
| `config_from_text` | A runner name that is empty or holds whitespace is refused as not one word. | `runner_name_empty`, `runner_name_whitespace`, `runner_name_embedded_whitespace` |
| `config_from_text` | A runner name holding `:` is refused. | `runner_name_colon` |
| `config_from_text` | A runner name declared twice is refused. | `runner_name_duplicate` |
| `config_from_text` | A runner name may be the word of another kind. | `runner_name_other_kind_is_legal` |
