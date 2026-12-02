//! left_out_fix: the command that brings a left-out path into the folder, the last line of `ccjin run`'s refusal
//! (spec s8).

/// The command that checks `path` out in this folder: `jj sparse set --add <path>` when the folder is a jj one (`jj`
/// wins over `has_mr`), else `mr need <path>` when `mr` is installed, else `git sparse-checkout add <path>`. The
/// caller decides both: `jj` when the top has a `.jj` folder, `has_mr` when `mr` is on the path.
pub(crate) fn left_out_fix(path: &str, jj: bool, has_mr: bool) -> String {
    match (jj, has_mr) {
        (true, _) => format!("jj sparse set --add {path}"),
        (false, true) => format!("mr need {path}"),
        (false, false) => format!("git sparse-checkout add {path}"),
    }
}
