# cjin-tracer-contract

Development contract. This test-only package exports no library API. The shared suite in `cjin-tracer-contract/tests/` covers `cjin-tracer-procio`, `tracer-fake`.

| Public operation | Condition | Test |
|---|---|---|
| `Tracer::trace` | Returns exit status, output and the opened path with its worktree read kind. | `returns_exit_output_and_opened_path` |
| `Procio::trace` | Homebrew bash opens LICENSE. The nested trace sees its open, with no unseen program. A sibling trace excludes that read. | `real_process_reports_ownership_of_the_read` |
