# cjin-tracer

Interface. The shared suite in `cjin-tracer-contract/tests/` covers `cjin-tracer-procio`, `tracer-fake`.

| Public operation | Condition | Test |
|---|---|---|
| `Tracer::trace` | `Traced.told` is true exactly when Jin ended the run because it was told to stop (procio's `Outcome::Told`). In that case `code` is `None`. | — |
| `Tracer::trace` | Returns exit status, output and the opened path with its worktree read kind. | `returns_exit_output_and_opened_path` |
