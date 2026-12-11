//! left_out_fix: the one next step that brings every left-out path into the folder, the last line of `ccjin run`'s
//! and `ccjin learn`'s refusal (spec s8).
use crate::{path_from_folder, shell_path, shell_quote};

/// The command that checks `paths` (each a path, or a folder named once, from the repository's top) out in this
/// folder, in the order given: `jj sparse set --add=<a> --add=<b>` when the folder is a jj one (`jj` wins over
/// `wuji`), else `ccwuji need <a>; ccwuji need <b>` when Wuji is installed (it takes one path a call), else a git
/// `sparse-checkout add`. The caller decides all three: `jj` when the top has a `.jj` folder, `wuji` when `ccwuji` is
/// on the path, `cone` from the folder's sparse mode. Each form is written for `ran_in`, the folder ccjin ran in
/// ('/'-separated from the top, "" at the top) (spec s5), and every word in it is one sh word (`shell_quote`), so the
/// step works pasted into sh there:
/// - jj: each path from the top, as jj reads a path from the top wherever it runs, joined to its option as one word
///   `--add=<path>`, so jj never reads a path that starts with `-` as an option of its own (spec s8).
/// - ccwuji: each path from the top, as it is: no `./` before a dash-led path, since ccwuji refuses a `.` component.
/// - cone mode: `git sparse-checkout add <a> <b>`, each path written from `ran_in` by `shell_path` (`./` before a
///   dash-led path), as cone git reads a path from the folder it runs in.
/// - non-cone mode: `git -C <up> sparse-checkout add <a> <b>`, `<up>` the way from `ran_in` to the top (no `-C` at
///   the top), because non-cone git refuses `sparse-checkout` from a subfolder whatever the path. It reads each path
///   as a gitignore pattern, anchored at the top: a path with no '/', or one that starts with `-` (which git would
///   read as an option), gets a leading '/'; any other path with a '/' is already anchored. First each character a
///   gitignore pattern reads as special is escaped with a backslash, so the pattern names only that path: every
///   `\`, `*`, `?` and `[`; a `!` or `#` that starts the pattern; and each space in the run of spaces that ends the
///   path. Then every pattern is quoted by `shell_quote` (spec s5), so one holding a space or a single quote is
///   single-quoted even where nothing was escaped.
pub(crate) fn left_out_fix(paths: &[String], jj: bool, wuji: bool, cone: bool, ran_in: &str) -> String {
    let words = |word: &dyn Fn(&str) -> String| paths.iter().map(|p| word(p)).collect::<Vec<_>>();
    match (jj, wuji, cone) {
        (true, _, _) => format!("jj sparse set {}", words(&|p| shell_quote(&format!("--add={p}"))).join(" ")),
        (false, true, _) => words(&|p| format!("ccwuji need {}", shell_quote(p))).join("; "),
        (false, false, true) => {
            format!("git sparse-checkout add {}", words(&|p| shell_path(&path_from_folder(p, ran_in))).join(" "))
        }
        (false, false, false) => {
            let up = path_from_folder("", ran_in);
            let at = if up == "." { String::new() } else { format!("-C {up} ") };
            format!("git {at}sparse-checkout add {}", words(&|p| shell_quote(&pattern(p))).join(" "))
        }
    }
}

/// `p` as the gitignore pattern, anchored at the top, that non-cone git reads as `p` itself (the rules above).
fn pattern(p: &str) -> String {
    let unanchored = p.contains('/') && !p.starts_with('-');
    let trailing_from = p.trim_end_matches(' ').len();
    let mut body = String::from(if unanchored { "" } else { "/" });
    for (i, c) in p.char_indices() {
        if matches!(c, '\\' | '*' | '?' | '[') || (i == 0 && unanchored && matches!(c, '!' | '#')) || i >= trailing_from
        {
            body.push('\\');
        }
        body.push(c);
    }
    body
}
