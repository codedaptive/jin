# cjin-rows

Stored input kinds, states and the interface for reading inputs.

| Public operation | Condition | Test |
|---|---|---|
| `Row::new` | The stored kind labels, path, hash and absent and directory markers keep their wire values. | `stored_kinds_and_path_states_are_stable` |
| `blob_id` | Empty and nonempty files have Git-compatible content hashes. | `hashes_the_git_blob_header_as_well_as_the_bytes` |
| `settled` | Lock-file, toolchain, compiler-variable, platform, isolation, tool and program rows are settled; source, manifests, caller variables and outside files are not. | `lock_toolchain_compiler_platform_and_isolation_rows_are_settled` |
| `RowSource` | Worktree, commit, read and change conditions run against the evaluator. | [Evaluator conditions](../cjin-evaluator/CONDITIONS.md) and [execution refusals](../cjin-execution/CONDITIONS.md) |
