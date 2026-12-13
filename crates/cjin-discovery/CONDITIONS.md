# cjin-discovery

Logic. Source discovery uses the runner and store interfaces.

| Public operation | Condition | Test |
|---|---|---|
| `matching_inventory` | A registration must be nonempty and every row must still match. | `empty_and_stale_inventories_cannot_answer` |
| `discover_all` | Only stale or new roots are built and listed. Subsequent discovery uses the saved inventory. | `relists_only_changed_roots` |
