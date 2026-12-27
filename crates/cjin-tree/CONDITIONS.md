# cjin-tree

Data. A tree can hold file states or just directory membership.

| Public operation | Condition | Test |
|---|---|---|
| `CommitTree::from_paths, list, names_hash` | Nested paths contribute parent entries. A listing keeps the names the given rule does not pass over and hashes them sorted under the `names:` prefix, each name with its length. Unknown folders yield a dash. | `listings_include_parents_and_skip_caches` |
| `passed_over` | Python caches, the state folder, set-aside output and a dot folder holding no tracked file are passed over; other names are kept. | `passed_over_passes_over_the_walks_names` |
| `CommitTree::is_folder` | A path is a folder when the tree holds names under it. | `is_folder_is_true_only_for_a_folder_of_the_tree` |
| `CommitTree::state` | Directory slashes are optional and unknown paths yield a dash. | `listings_include_parents_and_skip_caches` |
