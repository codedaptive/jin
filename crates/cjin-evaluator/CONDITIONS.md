# cjin-evaluator

Implementation of the `RowSource` interface. Worktree inputs, file events and machine state.

| Public operation | Condition | Test |
|---|---|---|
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
| `current` | `Package.resolved` keeps its stored hash unless declared outside. | `package_resolved_keeps_its_stored_hash_unless_declared_outside` |
| `Evaluator::with_ignored, rows_from_reads` | An ignored file the command read is a worktree row hashed by its bytes and stale when it changes, never refused as untracked; an ignored file nothing reads makes no row; a tracked ignored file stays tracked; an ignored read under build output is still dropped. | `rows_from_reads_treats_an_ignored_read_as_an_input` |
