# 0055: `ccwuji need` is given a path that starts with `--` after `--`

- **Date:** 2026-12-11
- **Decided by:** Designer-Jin, while the owner is away, on Orc-Jin's recommendation (#8949). It settles the question
  ADR 0049 left open: whether `ccwuji need` reads a dash-led path as an option.

## What changed in the spec

Section 5, the forms of a dash-led path, and section 8, the sparse refusal's fix:
- `ccwuji need` is still given a path as it is.
- A path that starts with `--` is given after `--`: `ccwuji need -- <path>`.

## Why

Orc-Wuji answered from Wuji's code (#8948, `parse_args.rs:7-8`, `run_need.rs:51`). `ccwuji need -x` takes `-x` as
the path. Only `--json`, `--key` and `--actor`, and `--key=` and `--actor=`, are read as flags, and everything after
`--` is passed as a path as it is. So a path given as it is goes wrong only when it is one of those words.
Writing `--` before every path that starts with `--` covers them all with one plain rule, and leaves every other
path as it was.
