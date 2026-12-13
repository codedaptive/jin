# cjin-config

Pure logic. Parsing only uses the supplied text and diagnostic path.

| Public operation | Condition | Test |
|---|---|---|
| `config_from_text` | Cargo and pytest are accepted with the default feedback settings. | `accepts_known_kinds_with_defaults` |
| `config_from_text` | Legacy tables, unknown keys or runners and invalid TOML report the path. | `rejects_old_unknown_and_malformed_config` |
