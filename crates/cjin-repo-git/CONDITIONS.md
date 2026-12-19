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
| `git_lines` | A git whose output a process it left holds open answers with what was read, and the held line names that process by program and pid (SPEC-jin 10.12). | `a_git_whose_output_is_held_open_answers_and_is_named_once` |
| `git_lines` | A git call that ends after the stop signal answers the stop; an answer read in the grace is not used (SPEC-jin 10.10). | `a_git_answer_read_after_the_stop_is_not_used` |
| `open_repo, Repository::file_states_at` | A stop (cjin_runner::ended_by_stop), a git cut by the bound (cjin_runner::at_bound) or a git tool fault (4:) reaches the caller as git_call gave it; only another git failure asks to commit once or reports a bad revision. | `roots_error_tests: roots_error`, `passes_through_tests: passes_through` |
| `Repository::files, left_out_files` | A stop ends an in-flight tracked read and its git process group and prevents another start (SPEC-jin 10.10). | `a_stop_ends_git_calls_and_starts_none` |
| `Repository::files, left_out_files` | A tracked read in flight at the `--within` bound answers `at_bound` and its git is ended (SPEC-jin 10.13, 10.3). | `tracked_reads_end_at_the_invocation_bound` |
| `masked_urls` | Each `://` starts a segment masked through the last user character before `@`, even across `/`. Segments without `@` stay intact. | `masked_urls_tests::masks_each_url_user_part` |
| `failure_reason` | Only exit 128 reporting a non-repository becomes `not a working copy`. Other failures show trimmed, masked stderr and, on Unix signal termination, the masked command and signal number. | `failure_reason_tests::reports_the_git_failure` |
| `parse_tracked` | Entries keep first mode, id and order; left out wins over missing over checked out. An unreadable record fails the entire list. | `parse_tracked_tests::parse_tracked` |
| `parse_status` | Ordinary and unmerged records keep their complete paths, ignoring empty paths and other records. | `parse_status_tests::parse_status` |
| `state_of_mode` | Executables, links and nested repositories append `+x`, `@` and `/`; other modes keep the id alone. | `state_of_mode_tests::state_of_mode` |
