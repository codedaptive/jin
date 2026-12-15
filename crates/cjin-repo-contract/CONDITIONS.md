# cjin-repo-contract

Development contract. This test-only package exports no library API. The shared suite in `cjin-repo-contract/tests/` covers `cjin-repo-git`, `repo-fake`.

| Public operation | Condition | Test |
|---|---|---|
| `Repository::files` | Both sets include indexed paths. Only the visible set includes nonignored new files. Ignored files are absent. | `visible_adds_only_unignored_files` |
| `Repository::file_states, FileStates::file, code_hash` | A file holds its index entry's id, or its worktree bytes' id when edited; a deleted file is absent; a file a sparse checkout leaves out is its index entry; a new unignored file is hashed and an ignored one left out; an executable carries `+x`. A zone's code hash covers its paths by whole parts and changes only with them. | `file_states_are_the_index_with_worktree_edits_and_a_left_out_file_is_its_index_entry` |
