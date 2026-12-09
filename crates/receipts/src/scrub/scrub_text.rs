use std::path::Path;

use super::{is_absolute, person_values, remove_secrets, replace_env_values, ScrubContext, ENV, HOST, PATH, PATH_STOPS};

/// `text` safe to share, in four steps:
/// 1. a path under `repo_root` is written from the repository's top (`<repo_root>/x` -> `x`);
/// 2. each value and the host name are matched as one exact string on the text as written, and matches that overlap
///    come out as one marker: `[host]` when the stretch holds the host name, else `[path]` when its first match is a
///    path value, else `[env]`. The values are each value in `ctx.env_values` of at least 8 characters
///    wherever it appears, and the values of `USER`, `LOGNAME`, `HOME`, `USERNAME` and `USERPROFILE` in this
///    process's environment whatever their length, but only when `ctx.env_values` holds them (the context decides
///    which values are the caller's) and they hold a letter or digit (`HOME=/` names nobody). A host or person value
///    under 8 characters is taken out only where it stands as a word of its own;
/// 3. any other absolute path (`/` and a character that is neither whitespace nor a `PATH_STOPS` character, `~/`, or
///    a drive such as `C:\`) becomes `[path]`, up to the whitespace or `PATH_STOPS` character ending it, running on
///    through any `[path]`, `[env]` or `[host]` met there (a path that starts with a value's `[path]` is one path
///    too);
/// 4. `remove_secrets`.
///
/// The person's values are taken out whole in step 2, before step 3 can cut a path at a space inside one.
pub fn scrub_text(text: &str, ctx: &ScrubContext) -> String {
    let mut person = person_values(|name| std::env::var(name).ok());
    person.retain(|value| ctx.env_values.contains(value));
    remove_secrets(&replace_absolute_paths(&replace_env_values(
        &relative_to_root(text, &ctx.repo_root),
        &ctx.env_values,
        &person,
        &ctx.host_name,
    )))
}

/// `text` with the `<repo_root>/` prefix taken off each path that starts with it.
fn relative_to_root(text: &str, repo_root: &Path) -> String {
    let root = repo_root.to_string_lossy();
    let root = root.trim_end_matches('/');
    if root.is_empty() {
        return text.to_owned();
    }
    let prefix = format!("{root}/");
    let mut out = String::with_capacity(text.len());
    let mut copied = 0;
    for (at, _) in text.match_indices(&prefix) {
        if starts_a_path(text, at) {
            out.push_str(&text[copied..at]);
            copied = at + prefix.len();
        }
    }
    out.push_str(&text[copied..]);
    out
}

/// `text` with each absolute path, or path starting with a value's `[path]`, replaced by one `[path]` that runs
/// as far as `path_len` says.
fn replace_absolute_paths(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while let Some(c) = text[at..].chars().next() {
        let rest = &text[at..];
        if starts_a_path(text, at) && (is_absolute(rest) || rest.starts_with(PATH)) {
            out.push_str(PATH);
            at += path_len(rest);
        } else {
            out.push(c);
            at += c.len_utf8();
        }
    }
    out
}

/// The byte length of the path `rest` starts with: up to the first whitespace or `PATH_STOPS` character, running on
/// through each `[path]`, `[env]` or `[host]` met there, so a value or host taken out of the middle of a path does not
/// split it.
fn path_len(rest: &str) -> usize {
    let mut len = 0;
    loop {
        let tail = &rest[len..];
        len += tail.find(|c: char| c.is_whitespace() || PATH_STOPS.contains(c)).unwrap_or(tail.len());
        match [PATH, ENV, HOST].into_iter().find(|marker| rest[len..].starts_with(marker)) {
            Some(marker) => len += marker.len(),
            None => return len,
        }
    }
}

/// Whether a path can start at byte `at`: at the start of the text or after a character that is not part of a
/// path, so the `/b` in `a/b` is not taken for a path of its own.
fn starts_a_path(text: &str, at: usize) -> bool {
    text[..at].chars().next_back().is_none_or(|before| !is_path_char(before))
}

fn is_path_char(c: char) -> bool {
    c.is_alphanumeric() || "._-~/".contains(c)
}
