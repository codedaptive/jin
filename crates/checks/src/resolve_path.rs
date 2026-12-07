//! Resolves a path written in a check file to a normalised repository-relative path.

use crate::value_error::ValueError;

/// `rel`, written relative to the check file's folder `dir` (`.` at the root), as a repository-relative path:
/// `.` and `..` folded, no trailing `/`, the root itself is `.`.
/// With `may_leave` (the `outside` field) the result may start with `..` or be absolute; without it, an absolute
/// path or one above the root is an error pointing at byte offset `at`.
pub(crate) fn resolve_path(dir: &str, rel: &str, may_leave: bool, at: usize) -> Result<String, ValueError> {
    let absolute = rel.starts_with('/');
    if absolute && !may_leave {
        return Err(error(at, "the path is absolute", "write it relative to the file's folder"));
    }
    let start = if absolute { "" } else { dir };
    let mut parts: Vec<&str> = Vec::new();
    for part in start.split('/').chain(rel.split('/')) {
        match part {
            "" | "." => {}
            ".." => match parts.last() {
                Some(&last) if last != ".." => {
                    parts.pop();
                }
                // `..` at the root of an absolute path stays at the root, as the file system does.
                _ if absolute => {}
                _ if may_leave => parts.push(".."),
                _ => {
                    return Err(error(
                        at,
                        "the path leaves the repository",
                        "name a path inside the repository, or list it in outside",
                    ))
                }
            },
            _ => parts.push(part),
        }
    }
    let joined = parts.join("/");
    Ok(match (absolute, joined.is_empty()) {
        (true, _) => format!("/{joined}"),
        (false, true) => ".".to_string(),
        (false, false) => joined,
    })
}

fn error(at: usize, what: &str, fix: &str) -> ValueError {
    ValueError { at, what: what.to_string(), fix: fix.to_string() }
}

#[cfg(test)]
#[path = "resolve_path_tests.rs"]
mod resolve_path_tests;
