# cjin-depth

Pure logic. Dependency traversal consumes metadata as data.

| Public operation | Condition | Test |
|---|---|---|
| `deep_feedback` | Root dev edges count. Nested dev edges cannot loop. The longest path groups tests and the recommendation skips interfaces. | `longest_path_follows_dev_only_at_root` |
| `deep_feedback` | At the limit, in program packages or without metadata there is no warning. Recommendations can be disabled. | `skips_programs_missing_metadata_and_depth_at_limit` |
| `deep_feedback` | Build edges, proc macros and registry dependencies do not add links. | `build_edges_macros_and_external_sources_do_not_count` |
