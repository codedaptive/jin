# cjin-repo

Interface. The shared suite in `cjin-repo-contract/tests/` covers `cjin-repo-git`, `repo-fake`.

| Public operation | Condition | Test |
|---|---|---|
| `Repository::head` | Git answers the commit HEAD names, a linked worktree its own; `Ok(None)` with no commit yet or outside a repository. | `cjin-repo-contract/tests/head.rs::head_is_the_commit_head_names`, `cjin-repo-contract/tests/head.rs::head_without_a_commit_is_none` |
| `Repository::live_set` | Git lists worktrees still on disk and local branch tips, or answers `Ok(None)` outside a repository. | `cjin-repo-contract/tests/live_set.rs::live_set_contains_existing_worktrees_and_local_branch_tips`, `cjin-repo-contract/tests/live_set.rs::live_set_outside_a_repository_is_none` |
| `Repository::files` | Both sets include indexed paths. Only the visible set includes nonignored new files. The ignored set lists each untracked ignored file, those inside an ignored folder one by one, with no folder entry; a tracked file that matches an ignore rule stays in the tracked set only. | `cjin-repo-contract/tests/contract.rs::visible_adds_only_unignored_files` |
| `Repository::left_out_files` | Only the tracked files a sparse checkout leaves out (skip-worktree) are listed, with forward slashes; a tracked file deleted from the worktree is not. Checked against `cjin-repo-git` only; the trait's default, which `repo-fake` keeps, is empty. | `cjin-repo-contract/tests/contract.rs::a_sparse_folders_left_out_files_are_the_skip_worktree_entries_only` |
| `Repository::file_states, FileStates::file, code_hash` | A file holds its index entry's id, or its worktree bytes' id when edited; a deleted file is absent; a file a sparse checkout leaves out is its index entry; a new unignored file is hashed and an ignored one left out; an executable carries `+x`. A zone's code hash covers its paths by whole parts and changes only with them. | `cjin-repo-contract/tests/contract.rs::file_states_are_the_index_with_worktree_edits_and_a_left_out_file_is_its_index_entry` |
| `Repository::is_ancestor` | Git accepts a full or short commit ID. HEAD and its ancestors answer yes; an unrelated or unknown commit answers no. Other Git failures return an error naming the fault. The trait defaults to `Ok(false)`. | `cjin-repo-contract/tests/is_ancestor.rs::is_ancestor_answers_head_and_its_ancestors_only` |
