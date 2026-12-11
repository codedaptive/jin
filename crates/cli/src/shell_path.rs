//! shell_path: a path as one sh word for a command that reads it from the folder it runs in.

use crate::shell_quote;

/// `path` as one sh word for a command that reads a path from the folder it runs in (`git add`, `git sparse-checkout
/// add` in cone mode): a path that starts with `-` gets `./` before it, so the command does not read it as an
/// option, then it is quoted by `shell_quote`. jj and ccwuji refuse a `.` component, so neither uses this: jj's paths
/// take the form `--add=<path>`, and ccwuji's are given as they are, each quoted by `shell_quote` alone.
pub(crate) fn shell_path(path: &str) -> String {
    if path.starts_with('-') {
        return shell_quote(&format!("./{path}"));
    }
    shell_quote(path)
}
