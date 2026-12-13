# cjin-execution

Implementation. Shared local process preparation, file observation and input evaluation.

| Public operation | Condition | Test |
|---|---|---|
| `Evaluator::new, current, now, forget` | File hashes are cached until reset. Probes and declarations use their own kinds. | `worktree_cache_refreshes_and_preserves_kinds` |
| `platform, blob_id` | Uses OS and architecture and Git blob framing for content. | `worktree_cache_refreshes_and_preserves_kinds` |
| `Evaluator::at_commit, with_visible` | A commit supplies states and listings. Visible paths affect only worktree listings. | `visible_listings_and_commit_states_override_disk` |
| `list_rows` | Recurses into sources and omits hidden, build and cache folders. | `listing_skips_hidden_cache_and_target` |
| `rows_from_reads` | A missing probe is registered by existence. Scratch reads are omitted. | `skips_scratch_and_registers_missing_probes` |
| `Watch::start, take` | An untouched temporary directory starts with no lost or changed events. | `watch_starts_with_empty_history` |
| `Context::runner, pycache, bin_dir` | Unknown runners return none. Bytecode and binary folders are private to the session. | `session_paths_and_edit_detection` |
| `begin, changed_since` | Resets the cached snapshot and detects newer existing inputs. | `session_paths_and_edit_detection` |
| `execute` | A scripted trace with an unseen reader refuses registration. | `unseen_reader_refuses_recording` |
