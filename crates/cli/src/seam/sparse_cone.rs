//! sparse_cone: whether a folder's sparse checkout is in cone mode, read from what git's config gave.

/// True only when `git config --get --type=bool core.sparseCheckoutCone` exited 0 (`code`) and printed exactly `true`
/// (`stdout`, trimmed): only `true` means cone. The read is git's effective config, not `--local`, because
/// `git sparse-checkout set` writes the key into `.git/config.worktree`. An absent key (exit 1), `false`, a git that
/// failed and any other text are all non-cone, as git itself takes an unset key.
pub(super) fn sparse_cone(code: Option<i32>, stdout: &[u8]) -> bool {
    code == Some(0) && stdout.trim_ascii() == b"true"
}
