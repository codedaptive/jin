# cjin-evaluator

Implementation of the `RowSource` interface. Worktree inputs, file events and machine state.

| Public operation | Condition | Test |
|---|---|---|
| `changed_since` | A listing and a declared outside folder are judged by their names, never by a time: a tool cache written in one leaves it unchanged, a real file added changes it. A folder probe is judged by its kind (still a folder), never by a time. | `a_tool_cache_written_in_a_folder_leaves_its_folder_rows_unchanged` |
| `Changes::handle_event` | An event on an existing folder that is not a create, remove or rename is not a change; the watcher passes over what the walk passes over, taking no file as tracked when it is given none. | `a_folder_event_with_no_name_change_is_not_a_change` |
| `with_outside, rows_from_reads` | A declared outside folder is walked once when the evaluator is built; a read under it carries the folder's names row, and a name added during the run is a change. | `a_real_file_added_in_a_declared_outside_folder_is_a_change` |
| `list_rows, now` | The walk and a listing pass over Jin's state folder, untracked build output, Python caches and untracked dot folders. | `names_the_walk_passes_over_leave_a_listing_unchanged` |
| `Evaluator::rows_from_reads` | A tracked file under `target/` is a worktree row; an untracked file there is neither a row nor refused as untracked. | `tracked_build_output_is_a_worktree_row_but_untracked_build_output_is_ignored` |
| `Evaluator::new, current, now, forget` | File hashes are cached until reset. Probes and declarations use their own kinds. | `worktree_cache_refreshes_and_preserves_kinds` |
| `platform` | Uses OS and architecture. | `worktree_cache_refreshes_and_preserves_kinds` |
| `Evaluator::at_commit, with_visible` | A commit supplies states and listings. Visible paths affect only worktree listings. | `visible_listings_and_commit_states_override_disk` |
| `list_rows` | Recurses into sources and omits hidden, build and cache folders. | `listing_skips_hidden_cache_and_target` |
| `rows_from_reads` | A missing probe is registered by existence. Scratch reads are omitted. | `skips_scratch_and_registers_missing_probes` |
| `Changes::handle_event, take` | A polled write produces an event, draining clears paths and notification errors persist. | `watch_reports_an_edit_and_drains_it` |
| `Evaluator::excluding` | Private state and tool reads are omitted. A similar prefix and an unrelated untracked input remain visible. | `excludes_private_state_and_tools_but_not_neighbors` |
| `Evaluator::current` | An undeclared file outside the worktree, a program, a lock file, a compiler variable, the platform, an isolation, a tool version and a Python environment keep their stored hash. | `rows_outside_the_code_keep_their_stored_hash` |
| `Evaluator::with_outside, current, declared_outside` | A file under a declared `outside` entry makes a result stale when it changes; a read outside the worktree is a row only when declared. | `a_file_declared_outside_makes_a_result_stale` |
| `Evaluator::current` | An edited worktree file still differs from its stored hash. | `an_edited_worktree_file_is_still_stale` |
| `Evaluator::current` | A declared outside file is compared by its bytes: an edit of the same size and time is stale. | `a_declared_outside_file_is_compared_by_its_bytes` |
| `Evaluator::current, rows_from_reads` | A declaration wins over every exclusion: a declared lock or toolchain file, or a file under `target/`, is a row and stale when edited. | `a_declaration_wins_over_lock_toolchain_and_every_exclusion` |
| `Evaluator::rows_from_reads` | A declared file the command created is still a row, never an output: a declaration wins over every exclusion. | `a_declared_file_the_command_created_is_still_a_row` |
| `current` | A `Package.resolved` git tracks keeps its stored hash unless declared outside; one git does not track is compared as any untracked file. | `package_resolved_keeps_its_stored_hash_only_when_tracked_and_not_declared_outside` |
| `Evaluator::with_ignored, rows_from_reads` | An ignored file the command read is a worktree row hashed by its bytes and stale when it changes, never refused as untracked; an ignored file nothing reads makes no row; a tracked ignored file stays tracked; an ignored read under build output is still dropped. | `rows_from_reads_treats_an_ignored_read_as_an_input` |
