# cjin-rows

Stored input kinds, states and the interface for reading inputs.

| Public operation | Condition | Test |
|---|---|---|
| `is_build_output` | A path git tracks is never build output, wherever it sits. An untracked path is build output or version-control state when its first folder is `.git`, `.jj`, `.jin` or `target`, a folder below the top is `target`, or any folder is `.build` or `.swiftpm`; any other path is not. | `is_build_output_classifies_paths_with_tracked_precedence` |
| `Row::new` | The stored kind labels, path, hash and absent and directory markers keep their wire values. | `stored_kinds_and_path_states_are_stable` |
| `blob_id` | Empty and nonempty files have Git-compatible content hashes. | `hashes_the_git_blob_header_as_well_as_the_bytes` |
| `settled` | Lock-file, toolchain, compiler-variable, platform, isolation, tool and program rows are settled by name; source, manifests, caller variables and outside files are not. | `lock_toolchain_compiler_platform_and_isolation_rows_are_settled` |
| `pinned` | A settled row is pinned, except that a lock or toolchain worktree or existence row is pinned only when git tracks its path. | `pinned_depends_on_tracked_lock_files` |
| `RowSource` | Worktree, commit, read and change conditions run against the evaluator. | [Evaluator conditions](../cjin-evaluator/CONDITIONS.md) and [execution refusals](../cjin-execution/CONDITIONS.md) |
| `left_out_read` | A read (open, stat or list), succeeded or failed, is a left-out read when its path is a left-out file, or a folder (the top included, written `""` or `.`) holding tracked files that are all left out. A partly left-out folder, a folder holding no tracked file and any other row kind are not. | `reads_of_left_out_paths` |
| `RowSource::absent_untracked` | A path the worktree does not hold is absent unless git tracks it; a path outside the top is judged as given. | `only_missing_untracked_paths_are_absent` |
