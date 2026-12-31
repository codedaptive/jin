# 0356: procio readies every git command

- **Date:** 2026-12-29
- **Decided by:** Designer-Jin, answering Orc-Jin (#43781, after Kong's finding on fixture-git-env). Bob may overturn it.

## What changed

- **Rule 15.16 (new):** procio gives the one way to ready a git command. It removes the variables that locate a
  repository or change how git reads a path, and the per-call configuration rule 11.8 already leaves unread. Every
  zone that starts git, in its code or its tests, takes it from procio and names its folder with `git -C`.

## Why

Runners made `cjin_runner::clear_git_overrides` public so their tests would stop inheriting `GIT_DIR`,
`GIT_WORK_TREE` and `GIT_INDEX_FILE`, which had reached the shared repository and damaged it. Kong found the same
exposure in the cli, acceptance, edges and store tests. House rule 1 gives the function one home that all its callers
reach. If the store and the edges called it in the runners, they would depend upward. A test-support crate would add
a crate to hold one function. procio is already the one place that runs another program, already readies every
child's environment, and depends on nothing of Jin's above it. The product's own git call in the runners
(`git_call_met`) is a caller too, so the function is product code, not a test helper.

## What it costs

The runners move the function down to procio and call it there. The store, edges and cli tests gain a
dev-dependency on procio, and each of their git spawns changes to use it. Until then, creator's rule (no `GIT_*`
exports around make or tests) covers the gap.
