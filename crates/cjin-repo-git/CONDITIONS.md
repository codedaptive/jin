# cjin-repo-git

Implementation. The shared suite in `cjin-repo-contract/tests/` covers `cjin-repo-git`, `repo-fake`. Additional checks live in this crate.

| Public operation | Condition | Test |
|---|---|---|
| `Repository::files` | Both sets include indexed paths. Only the visible set includes nonignored new files. Ignored files are absent. | `visible_adds_only_unignored_files` |
| `Repository::left_out_files` | Only the tracked files a sparse checkout leaves out (skip-worktree) are listed, with forward slashes; a tracked file deleted from the worktree is not. Checked against `cjin-repo-git` only; the trait's default, which `repo-fake` keeps, is empty. | `a_sparse_folders_left_out_files_are_the_skip_worktree_entries_only` |
| `Repository::file_states, FileStates::file, code_hash` | A file holds its index entry's id, or its worktree bytes' id when edited; a deleted file is absent; a file a sparse checkout leaves out is its index entry; a new unignored file is hashed and an ignored one left out; an executable carries `+x`. A zone's code hash covers its paths by whole parts and changes only with them. | `file_states_are_the_index_with_worktree_edits_and_a_left_out_file_is_its_index_entry` |
| `Repository::file_states` | A file git lists that cannot be read is an error naming it, never absent. | `an_unreadable_file_is_an_error_never_absent` |
| `Repository::file_states_at` | A revision's files carry the states `file_states` writes; only the edited, deleted and new files differ from the worktree; an unknown revision is refused by name. | `a_revisions_file_states_are_written_as_the_worktrees_are` |
| `open_repo, git_lines, read_tree` | A folder outside a worktree yields errors instead of an empty repository or tree. | `rejects_non_worktree_and_unknown_tree` |
| `open_repo, read_tree` | A merge selects the lowest root id. The commit keeps original file, executable, directory and absent states. | `lowest_root_and_commit_states_survive_worktree_changes` |
| `git_records` | Reads git's NUL-ended records, so paths are never quoted (covered by the contract suite's `a_revisions_paths_are_read_as_git_stores_them`). | `a_revisions_paths_are_read_as_git_stores_them` |
| `Repository::blobs` | Many blobs are read with one `git cat-file --batch`; an id git does not hold, or one that is not a blob id, is left out; a git that cannot answer is an error, never an empty map (covered by the contract suite). | `blobs_answer_ok_with_the_blobs_held_and_an_unreadable_repository_is_an_error` |
| `git_lines, git_records, Repository::blobs` | A stop ends a git call in flight with its process group and answers "because Jin was told to stop"; no git call starts after a stop (SPEC-jin 10.10). | `a_stop_ends_git_calls_and_starts_none` |
| `Repository::blobs` | A git that never reads its standard input cannot hold the call: the writer is given 2 s after git exits, then left (SPEC-jin 10.12). | `a_git_that_never_reads_its_input_does_not_hold_the_call` |
| `run_git` | A git call that ends after the stop signal, however it ends (exit, deadline, failed wait, or an answer read in the grace), answers the stop: never a tool fault, its answer unused (SPEC-jin 10.10) | `wait_answer_tests: wait_answer`, `a_git_answer_read_after_the_stop_is_not_used` |
| `run_git` | A git call gets 60 s (SPEC-jin 10.13); past it git is ended with every process it started and the answer is the tool fault git naming the command; under `--within` the deadline is cut to the bound, and a call the bound cut is stopped and left to run, never a fault (10.3). | `git_until_tests: git_until`, `wait_answer_tests: wait_answer`, `a_git_cut_by_the_bound_is_stopped_and_left_to_run` |
| `open_repo` | A stop, a git cut by the bound or a git tool fault reaches the caller as git gave it; only another git failure asks to commit once. | `roots_error_tests: roots_error` |
| `drain_git` | A git whose output a process it left holds open answers with what was read, and the held line names that process by program and pid (10.12). | `a_git_whose_output_is_held_open_answers_and_is_named_once` |
