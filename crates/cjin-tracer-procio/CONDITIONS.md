# cjin-tracer-procio

Implementation. The shared suite in `cjin-tracer-contract/tests/` covers `cjin-tracer-procio`, `tracer-fake`.

| Public operation | Condition | Test |
|---|---|---|
| `Tracer::trace` | Returns exit status, output and the opened path with its worktree read kind. | `returns_exit_output_and_opened_path` |
| `Procio::trace` | Homebrew bash opens LICENSE. The nested trace sees its open, with no unseen program. | `real_process_reports_ownership_of_the_read` |
| `Procio::trace` | Each traced run gets its own scratch `TMPDIR`, `cj-<pid>-<n>`. On Unix the run gets the real path of `/tmp/cj-<pid>-<n>` (`/private/tmp/...` on macOS) if it resolves, otherwise the original path. On Windows it gets the path under `std::env::temp_dir()` as is. | `the_tmpdir_a_run_sees_is_its_own_realpath`, `scratch_base_is_the_system_temp_folder_on_windows_and_tmp_on_unix` |
| `Procio::trace` | Keeps `PATH` and the caller's keep list. On Windows it also keeps `SystemRoot`, `ProgramFiles`, `ProgramFiles(x86)` and `ProgramData`. None of these defaults names a variable set by the scratch home (SPEC-jin 8.6). | `kept_names_returns_path_windows_tools_and_requested_names` |
