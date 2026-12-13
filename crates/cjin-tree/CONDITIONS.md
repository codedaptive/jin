# cjin-tree

Data. A tree can hold file states or just directory membership.

| Public operation | Condition | Test |
|---|---|---|
| `CommitTree::from_paths, list, listing_hash` | Nested paths contribute parent entries. Sorted names omit bytecode and pytest caches. Unknown folders yield a dash. | `listings_include_parents_and_skip_caches` |
| `CommitTree::state` | Directory slashes are optional and unknown paths yield a dash. | `listings_include_parents_and_skip_caches` |
