use super::option_words::option_words;

/// Options of `pipx run` that take a value, from `pipx run --help`.
const VALUED: &[&str] = &[
    "--python-args", "--with", "--spec", "--python", "--fetch-python", "--index-url", "-i", "--pip-args", "--cooldown",
    "--backend",
];
/// Options of `pipx run` that take none, from the same help. `--path` here and `--spec` above change where the app
/// comes from, not which word names it.
const FLAGS: &[&str] = &[
    "--quiet", "-q", "--verbose", "-v", "--skip-maintenance", "--global", "--no-cache", "--refresh", "--no-path-check",
    "--path", "--pypackages", "--fetch-missing-python", "--system-site-packages", "--editable", "-e",
];

/// What a `pipx` at `run[at]` starts, read from `pipx run --help`: `pipx run [options] app ...`, where `app ...` is
/// the "app/package name and any arguments to be passed to it". A listed option is skipped with its value
/// (`option_words`: the next word, or attached after `=`); the first other word is the app. None when the word after
/// `pipx` is not `run`, at an option the help does not list (`-h`, an abbreviated long option, grouped short options,
/// `--`, whose handling before an `app ...` remainder the help does not say), or when no app is named.
pub(crate) fn pipx_starts(run: &[String], at: usize) -> Option<usize> {
    if run.get(at + 1)? != "run" {
        return None;
    }
    let mut next = at + 2;
    loop {
        let word = run.get(next)?;
        if !word.starts_with('-') {
            return Some(next);
        }
        next += option_words(word, FLAGS, VALUED)?;
    }
}
