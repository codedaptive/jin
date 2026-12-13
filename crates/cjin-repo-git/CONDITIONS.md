# cjin-repo-git

Implementation. The shared suite in `cjin-repo-contract/tests/` covers `cjin-repo-git`, `repo-fake`. Additional checks live in this crate.

| Public operation | Condition | Test |
|---|---|---|
| `Repository::files` | Both sets include indexed paths. Only the visible set includes nonignored new files. Ignored files are absent. | `visible_adds_only_unignored_files` |
| `open_repo, git_lines, read_tree` | A folder outside a worktree yields errors instead of an empty repository or tree. | `rejects_non_worktree_and_unknown_tree` |
| `open_repo, read_tree` | A merge selects the lowest root id. The commit keeps original file, executable, directory and absent states. | `lowest_root_and_commit_states_survive_worktree_changes` |
