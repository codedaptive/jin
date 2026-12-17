# cjin-diff

Pure logic. A caller supplies the current state of each input.

| Public operation | Condition | Test |
|---|---|---|
| `registration_key, group_row` | Reordering and repeats leave the key unchanged. Changed state changes the key. Groups use the same digest. | `keys_ignore_order_and_repeats_but_include_state` |
| `diff_rows` | Returns only rows whose current hashes differ. | `diff_names_only_changed_inputs` |
| `expand_groups, current_hash` | Known groups use their recorded members. Missing groups stay in the diff and cannot match. | `group_uses_recorded_members_or_fails_closed` |
| `changed_members` | Reports individual changed members within a group. | `group_uses_recorded_members_or_fails_closed` |
