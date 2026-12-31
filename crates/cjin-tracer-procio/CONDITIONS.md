# cjin-tracer-procio

Implementation. The shared suite in `cjin-tracer-contract/tests/` covers `cjin-tracer-procio`, `tracer-fake`.

| Public operation | Condition | Test |
|---|---|---|
| `Tracer::trace` | Returns exit status, output and the opened path with its worktree read kind. | `returns_exit_output_and_opened_path` |
| `Procio::trace` | Homebrew bash opens LICENSE. The nested trace sees its open, with no unseen program. | `real_process_reports_ownership_of_the_read` |
| `Procio::trace` | The TMPDIR the run sees is its own realpath: no symlink in its path (macOS `/tmp` gives `/private/tmp`). | `the_tmpdir_a_run_sees_is_its_own_realpath` |
| `ProcioIn::trace` | A scratch folder that cannot hold the run's TMPDIR: the command still runs, untraced, and its one unseen entry names the reason. | `scratch_failure_runs_the_command_untraced` |
