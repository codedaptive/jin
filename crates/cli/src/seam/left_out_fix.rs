//! left_out_fix: the one next step that brings every left-out path into the folder, the last line of `ccjin run`'s
//! and `ccjin learn`'s refusal (spec s8).
use std::collections::HashSet;

use crate::{path_from_folder, shell_path, shell_quote};

/// The command that checks `paths` (each a path, or a folder named once, from the repository's top) out in this
/// folder, in the order given: `jj sparse set --add=<a> --add=<b>` when the folder is a jj one (`jj` wins over
/// `wuji`), else `ccwuji need <a>; ccwuji need <b>` when Wuji is installed (it takes one path a call), else a git
/// `sparse-checkout` step. The caller decides all three: `jj` when the top has a `.jj` folder, `wuji` when `ccwuji` is
/// on the path, `cone` from the folder's sparse mode. Each form is written for `ran_in`, the folder ccjin ran in
/// ('/'-separated from the top, "" at the top) (spec s5), and every word in it is one sh word (`shell_quote`), so the
/// step works pasted into sh there:
/// - jj: each path from the top, as jj reads a path from the top wherever it runs, joined to its option as one word
///   `--add=<path>`, so jj never reads a path that starts with `-` as an option of its own (spec s8).
/// - ccwuji: each path from the top, as it is: no `./` before a dash-led path, since ccwuji refuses a `.` component;
///   a path that starts with `--` comes after `--` (`ccwuji need -- <path>`), since `ccwuji need` reads `--json`,
///   `--key` and `--actor` as its own flags.
/// - cone mode: cone git takes folders only (`cone_folders`); `tracked` is every tracked path from the top, and a path
///   in it is a file, any other a folder. `git sparse-checkout add <a> <b>`, each folder written from `ran_in` by
///   `shell_path` (`./` before a dash-led path) with no escapes, as cone git reads a path from the folder it runs in,
///   and `--skip-checks` once when a folder holds `*`, `?`, `[`, `]` or `\`, which cone git otherwise refuses as a
///   pattern. With no folder left, `git sparse-checkout reapply`, which brings back the top's files.
/// - non-cone mode: `git -C <up> sparse-checkout add <a> <b>`, `<up>` the way from `ran_in` to the top (no `-C` at
///   the top), because non-cone git refuses `sparse-checkout` from a subfolder whatever the path. It reads each path
///   as a gitignore pattern, anchored at the top: a path with no '/', or one that starts with `-` (which git would
///   read as an option), gets a leading '/'; any other path with a '/' is already anchored. First each character a
///   gitignore pattern reads as special is escaped with a backslash, so the pattern names only that path: every
///   `\`, `*`, `?` and `[`; a `!` or `#` that starts the pattern; and each space in the run of spaces that ends the
///   path. Then every pattern is quoted by `shell_quote` (spec s5), so one holding a space or a single quote is
///   single-quoted even where nothing was escaped.
pub(crate) fn left_out_fix(
    paths: &[String],
    tracked: &[String],
    jj: bool,
    wuji: bool,
    cone: bool,
    ran_in: &str,
) -> String {
    let words = |word: &dyn Fn(&str) -> String| paths.iter().map(|p| word(p)).collect::<Vec<_>>();
    match (jj, wuji, cone) {
        (true, _, _) => format!("jj sparse set {}", words(&|p| shell_quote(&format!("--add={p}"))).join(" ")),
        (false, true, _) => words(&|p| {
            let dashes = if p.starts_with("--") { "-- " } else { "" };
            format!("ccwuji need {dashes}{}", shell_quote(p))
        })
        .join("; "),
        (false, false, true) => cone_fix(&cone_folders(paths, tracked), ran_in),
        (false, false, false) => {
            let up = path_from_folder("", ran_in);
            let at = if up == "." { String::new() } else { format!("-C {up} ") };
            format!("git {at}sparse-checkout add {}", words(&|p| shell_quote(&pattern(p))).join(" "))
        }
    }
}

/// The folders cone git is given for `paths`: a file (a path in `tracked`) by its parent folder, a top-level file
/// not at all (cone git always takes the top's files), a folder as it is; each once, none under another named
/// folder, in first-appearance order.
fn cone_folders<'a>(paths: &'a [String], tracked: &[String]) -> Vec<&'a str> {
    let files: HashSet<&str> = tracked.iter().map(String::as_str).collect();
    let mut named: Vec<&str> = Vec::new();
    for p in paths {
        let folder = match files.contains(p.as_str()) {
            true => p.rsplit_once('/').map(|(parent, _)| parent),
            false => Some(p.as_str()),
        };
        if let Some(f) = folder.filter(|f| !named.contains(f)) {
            named.push(f);
        }
    }
    let under = |f: &str, g: &str| f.strip_prefix(g).is_some_and(|rest| rest.starts_with('/'));
    named.iter().copied().filter(|f| !named.iter().any(|g| under(f, g))).collect()
}

/// The cone-mode step for `folders`, each written from `ran_in` (the rules above).
fn cone_fix(folders: &[&str], ran_in: &str) -> String {
    if folders.is_empty() {
        return "git sparse-checkout reapply".to_string();
    }
    let special = folders.iter().any(|f| f.contains(['*', '?', '[', ']', '\\']));
    let skip = if special { "--skip-checks " } else { "" };
    let words: Vec<String> = folders.iter().map(|f| shell_path(&path_from_folder(f, ran_in))).collect();
    format!("git sparse-checkout add {skip}{}", words.join(" "))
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
