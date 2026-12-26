//! `resolve_against`: a path as a Windows process named it, made absolute against its current folder.
//!
//! Plain string work on Windows rules, so it gives the same answer on every host.

use std::path::PathBuf;

/// `named` resolved against `cwd`, the process's current folder at the call (`None` when none was reported):
///
/// 1. `/` becomes `\` in both; a leading `\??\` or `\\?\` is stripped, and then a leading `UNC\` becomes `\\`.
/// 2. `\\...` (UNC, `\\.\pipe\x` too), `X:\...` and `\Device\...` are already absolute.
/// 3. `X:rest` is `cwd\rest` when `cwd` is on drive X (ASCII case ignored), else `X:\rest`.
/// 4. `\rest` is `cwd`'s root (`X:` or `\\server\share`) followed by `\rest`.
/// 5. Anything else is `cwd\named`. With no `cwd`, 4 and 5 leave `named` as it is.
/// 6. Then `.` parts are dropped, `..` removes the part before it (never the root), repeated `\` become one (a
///    leading `\\` stays) and a trailing `\` is dropped unless the path is a drive root (`C:\`). Case is kept.
pub(crate) fn resolve_against(cwd: Option<&str>, named: &str) -> PathBuf {
    let named = plain(named);
    let cwd = cwd.map(plain);
    PathBuf::from(normalized(&absolute(cwd.as_deref(), &named)))
}

/// Step 1: `\` separators, no `\??\` or `\\?\` prefix, `\\` for `UNC\`.
fn plain(path: &str) -> String {
    let path = path.replace('/', "\\");
    let bare = path.strip_prefix(r"\??\").or_else(|| path.strip_prefix(r"\\?\")).unwrap_or(&path);
    match bare.strip_prefix(r"UNC\") {
        Some(rest) => format!(r"\\{rest}"),
        None => bare.to_string(),
    }
}

/// Steps 2 to 5.
fn absolute(cwd: Option<&str>, named: &str) -> String {
    if named.starts_with(r"\\") || named.starts_with(r"\Device\") {
        return named.to_string();
    }
    if let Some(drive) = drive_of(named) {
        let rest = &named[2..];
        return match cwd {
            _ if rest.starts_with('\\') => named.to_string(),
            Some(cwd) if drive_of(cwd).is_some_and(|own| own.eq_ignore_ascii_case(&drive)) => format!(r"{cwd}\{rest}"),
            _ => format!(r"{drive}:\{rest}"),
        };
    }
    match cwd {
        None => named.to_string(),
        Some(cwd) if named.starts_with('\\') => format!("{}{named}", split_root(cwd).0),
        Some(cwd) => format!(r"{cwd}\{named}"),
    }
}

/// The drive letter of a path that starts `X:`.
fn drive_of(path: &str) -> Option<char> {
    let mut chars = path.chars();
    match (chars.next(), chars.next()) {
        (Some(letter), Some(':')) if letter.is_ascii_alphabetic() => Some(letter),
        _ => None,
    }
}

/// The root of a resolved path: `X:`, `\\server\share`, `\` for a rooted path with no drive, or nothing for a
/// relative one; and the rest of the path after it.
fn split_root(path: &str) -> (String, &str) {
    if let Some(unc) = path.strip_prefix(r"\\") {
        let mut parts = unc.splitn(3, '\\');
        let server = parts.next().unwrap_or_default();
        return match parts.next() {
            Some(share) => (format!(r"\\{server}\{share}"), parts.next().unwrap_or_default()),
            None => (format!(r"\\{server}"), ""),
        };
    }
    if drive_of(path).is_some() {
        return (path[..2].to_string(), &path[2..]);
    }
    match path.strip_prefix('\\') {
        Some(rest) => ("\\".to_string(), rest),
        None => (String::new(), path),
    }
}

/// Step 6.
fn normalized(path: &str) -> String {
    let (root, rest) = split_root(path);
    let mut parts: Vec<&str> = Vec::new();
    for part in rest.split('\\') {
        match part {
            "" | "." => {}
            ".." if parts.last().is_some_and(|last| *last != "..") => {
                parts.pop();
            }
            ".." if !root.is_empty() => {}
            part => parts.push(part),
        }
    }
    let joined = parts.join(r"\");
    match (root.as_str(), joined.is_empty()) {
        ("" | "\\", _) => format!("{root}{joined}"),
        (_, true) if drive_of(&root).is_some() => format!(r"{root}\"),
        (_, true) => root,
        _ => format!(r"{root}\{joined}"),
    }
}
