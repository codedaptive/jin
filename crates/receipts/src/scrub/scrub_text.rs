use std::path::Path;

use super::{remove_secrets, ScrubContext};

const PATH: &str = "[path]";
const HOST: &str = "[host]";
const ENV: &str = "[env]";

/// The shortest environment value that is replaced: shorter ones (`1`, `true`, `en_US`) are ordinary words that
/// would wipe out unrelated text and say nothing about the caller.
const MIN_ENV_CHARS: usize = 8;

/// Characters that end a path inside text: quotes and brackets around it, and list separators.
const PATH_STOPS: &str = "\"'`()<>[]{},;";

/// `text` safe to share: a path under `repo_root` is written from the repository's top (`<repo_root>/x` -> `x`),
/// any other absolute path (`/` and a non-space, `~/`, or a drive such as `C:\`) becomes `[path]`, the host name
/// `[host]` and each environment value of at least 8 characters `[env]`; then `remove_secrets`.
pub fn scrub_text(text: &str, ctx: &ScrubContext) -> String {
    let mut out = replace_absolute_paths(&relative_to_root(text, &ctx.repo_root));
    if !ctx.host_name.is_empty() {
        out = out.replace(&ctx.host_name, HOST);
    }
    let mut values: Vec<&String> =
        ctx.env_values.iter().filter(|value| value.chars().count() >= MIN_ENV_CHARS).collect();
    // Longest first, so a value that contains a shorter one is replaced whole.
    values.sort_by_key(|value| std::cmp::Reverse(value.len()));
    for value in values {
        out = out.replace(value.as_str(), ENV);
    }
    remove_secrets(&out)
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

/// `text` with each absolute path replaced by `[path]`, up to the whitespace or `PATH_STOPS` character ending it.
fn replace_absolute_paths(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while let Some(c) = text[at..].chars().next() {
        let rest = &text[at..];
        if starts_a_path(text, at) && is_absolute(rest) {
            out.push_str(PATH);
            at += rest.find(|c: char| c.is_whitespace() || PATH_STOPS.contains(c)).unwrap_or(rest.len());
        } else {
            out.push(c);
            at += c.len_utf8();
        }
    }
    out
}

/// Whether a path can start at byte `at`: at the start of the text or after a character that is not part of a
/// path, so the `/b` in `a/b` is not taken for a path of its own.
fn starts_a_path(text: &str, at: usize) -> bool {
    text[..at].chars().next_back().is_none_or(|before| !is_path_char(before))
}

fn is_path_char(c: char) -> bool {
    c.is_alphanumeric() || "._-~/".contains(c)
}

fn is_absolute(rest: &str) -> bool {
    let mut chars = rest.chars();
    match (chars.next(), chars.next(), chars.next()) {
        (Some('/'), Some(next), _) => !next.is_whitespace() && !PATH_STOPS.contains(next),
        (Some('~'), Some('/'), _) => true,
        (Some(drive), Some(':'), Some('\\')) => drive.is_ascii_alphabetic(),
        _ => false,
    }
}
