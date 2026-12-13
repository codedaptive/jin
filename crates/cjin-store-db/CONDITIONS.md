# cjin-store-db

Implementation. The shared suite in `cjin-store-contract/tests/` covers `cjin-store-db`, `store-memory`. Additional checks live in this crate.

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
| `open_store, store_path` | Read-only open cannot create a missing database. Write creates it and a compatible reader reopens it. | `existing_version_reopens_read_only` |
| `open_store` | A future ccjin schema is refused for both readers and writers. | `future_jin_schema_is_refused` |
