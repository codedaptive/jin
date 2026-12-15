# cjin-store-contract

Development contract. This test-only package exports no library API. The shared suite in `cjin-store-contract/tests/` covers `cjin-store-db`, `store-memory`.

| Public operation | Condition | Test |
|---|---|---|
| `Store::save_run, all_observations` | Concurrent writers append distinct IDs and leave one registration. | `concurrent_observations_survive` |
| `Store::forget_test` | Hides only observations of selected keys and keeps registrations. | `forget_only_selected_keys` |
| `Store::claim_batch, release_batch` | Only an owner releases. Live competitors are excluded by kind and stale owners can be replaced. | `claims_exclude_live_owners_only` |
| `Store::all_registrations, registrations_index, rows_of` | Duration, keys and input rows survive a save. | `registration_and_reverse_index` |
| `Store::all_groups, tests_for_paths, changed_registrations` | Direct and grouped paths respect hashes. Only changed states select a key. | `registration_and_reverse_index` |
| `Store::save_inventory, inventories_of` | The source scopes its tests, rows and key. | `inventory_and_platform_are_scoped` |
| `Store::set_recorded, is_recorded` | Completion is scoped to a platform. | `inventory_and_platform_are_scoped` |
| `Store::save_feedback, save_finding, findings, save_invocation` | Repeated feedback replaces its message. Independent findings append and a summary can be saved. | `feedback_replaces_and_findings_append` |
| `Store::save_runs` | Two overlapping sets share the common read, keep distinct outputs and select only readers of the changed version. | `overlapping_sets_keep_their_own_readers_and_outputs` |
