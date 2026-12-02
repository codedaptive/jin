//! left_out_fix: the command that brings a left-out path into the folder, the last line of `ccjin run`'s refusal
//! (spec s8).

/// The command that checks `path` out in this folder: `jj sparse set --add <path>` when the folder is a jj one (`jj`
/// wins over `mortar`), else `mr need <path>` when Mortar is installed, else `git sparse-checkout add <path>`. The
/// caller decides both: `jj` when the top has a `.jj` folder, `mortar` when `mr` is on the path.
pub(crate) fn left_out_fix(path: &str, jj: bool, mortar: bool) -> String {
    match (jj, mortar) {
        (true, _) => format!("jj sparse set --add {path}"),
        (false, true) => format!("mr need {path}"),
        (false, false) => format!("git sparse-checkout add {path}"),
    }
}
