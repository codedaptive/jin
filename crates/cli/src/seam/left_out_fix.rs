//! left_out_fix: the one next step that brings every left-out path into the folder, the last line of `ccjin run`'s
//! and `ccjin learn`'s refusal (spec s8).
use crate::path_from_folder;

/// The command that checks `paths` (each a path, or a folder named once, from the repository's top) out in this
/// folder, in the order given: `jj sparse set --add <a> --add <b>` when the folder is a jj one (`jj` wins over
/// `wuji`), else `ccwuji need <a>; ccwuji need <b>` when Wuji is installed (it takes one path a call), else a git
/// `sparse-checkout add`. The caller decides all three: `jj` when the top has a `.jj` folder, `wuji` when `ccwuji` is
/// on the path, `cone` from the folder's sparse mode. jj and ccwuji read a path from the repository's top wherever
/// they run, so theirs are the top paths. Each form is written for `ran_in`, the folder ccjin ran in ('/'-separated
/// from the top, "" at the top) (spec s5); a path is quoted only where the non-cone form escapes it (below), so a path
/// holding a space or a lone `'` and no gitignore special does not paste as is:
/// - cone mode: `git sparse-checkout add <a> <b>`, each path written from `ran_in`, as cone git reads a path from the
///   folder it runs in.
/// - non-cone mode: `git -C <up> sparse-checkout add <a> <b>`, `<up>` the way from `ran_in` to the top (no `-C` at
///   the top), because non-cone git refuses `sparse-checkout` from a subfolder whatever the path. It reads each path
///   as a gitignore pattern, so a bare one-name path would also match a same-named deeper path: a path with no '/'
///   gets a leading '/', which anchors it at the top; a path with a '/' is already anchored. Each character a
///   gitignore pattern reads as special is escaped with a backslash so the pattern names only that path: every `\`,
///   `*`, `?` and `[`; a `!` or `#` that starts the pattern; and each space in the run of spaces that ends the path.
///   A path that needed an escape is put in single quotes, so the shell keeps its backslashes, with each `'` inside
///   it written `'\''`; a path that needed none is written bare.
pub(crate) fn left_out_fix(paths: &[String], jj: bool, wuji: bool, cone: bool, ran_in: &str) -> String {
    match (jj, wuji, cone) {
        (true, _, _) => format!("jj sparse set{}", paths.iter().map(|p| format!(" --add {p}")).collect::<String>()),
        (false, true, _) => paths.iter().map(|p| format!("ccwuji need {p}")).collect::<Vec<_>>().join("; "),
        (false, false, true) => format!(
            "git sparse-checkout add {}",
            paths.iter().map(|p| path_from_folder(p, ran_in)).collect::<Vec<_>>().join(" ")
        ),
        (false, false, false) => {
            let up = path_from_folder("", ran_in);
            let at = if up == "." { String::new() } else { format!("-C {up} ") };
            format!("git {at}sparse-checkout add {}", paths.iter().map(|p| pattern(p)).collect::<Vec<_>>().join(" "))
        }
    }
}

/// `p` as the gitignore pattern, anchored at the top, that non-cone git reads as `p` itself (the rules above).
fn pattern(p: &str) -> String {
    let nested = p.contains('/');
    let trailing_from = p.trim_end_matches(' ').len();
    let mut body = String::from(if nested { "" } else { "/" });
    let mut escaped = false;
    for (i, c) in p.char_indices() {
        let special = matches!(c, '\\' | '*' | '?' | '[')
            || (i == 0 && nested && matches!(c, '!' | '#'))
            || i >= trailing_from;
        if special {
            body.push('\\');
            escaped = true;
        }
        body.push(c);
    }
    if escaped { format!("'{}'", body.replace('\'', r"'\''")) } else { body }
}
