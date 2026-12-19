# cjin-tracer

Interface. The shared suite in `cjin-tracer-contract/tests/` covers `cjin-tracer-procio`, `tracer-fake`.

| Public operation | Condition | Test |
|---|---|---|
| `Tracer::trace` | `Traced.told` is true exactly for `Outcome::Told` and `Outcome::NotLaunched`. Both have `code` set to `None` (SPEC-jin 10.10). | `cjin-tracer-procio: stop_flags_distinguish_refusal_from_interruption` |
| `Tracer::trace` | `Traced.refused` is true only for `Outcome::NotLaunched`: procio did not start the run because Jin had already been told to stop (SPEC-jin 10.10). | `cjin-tracer-procio: stop_flags_distinguish_refusal_from_interruption` |
| `Tracer::trace` | Returns exit status, output and the opened path with its worktree read kind. | `returns_exit_output_and_opened_path` |
