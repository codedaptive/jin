//! left_out_fix: the one next step that brings every left-out path into the folder, the last line of `ccjin run`'s
//! and `ccjin learn`'s refusal (spec s8).

/// The command that checks `paths` (each a path, or a folder named once) out in this folder, in the order given:
/// `jj sparse set --add <a> --add <b>` when the folder is a jj one (`jj` wins over `mortar`), else
/// `mr need <a>; mr need <b>` when Mortar is installed (it takes one path a call), else
/// `git sparse-checkout add <a> <b>`. The caller decides both: `jj` when the top has a `.jj` folder, `mortar` when
/// `mr` is on the path.
pub(crate) fn left_out_fix(paths: &[String], jj: bool, mortar: bool) -> String {
    match (jj, mortar) {
        (true, _) => format!("jj sparse set{}", paths.iter().map(|p| format!(" --add {p}")).collect::<String>()),
        (false, true) => paths.iter().map(|p| format!("mr need {p}")).collect::<Vec<_>>().join("; "),
        (false, false) => format!("git sparse-checkout add {}", paths.join(" ")),
    }
}
