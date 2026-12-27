use std::{io, path::Path};

pub(crate) fn unplaced_line(
    commit: &str,
    path: &Path,
    reason: &io::Error,
    discard: Option<(&Path, &io::Error)>,
) -> String {
    let line = format!("could not remove {}: {reason}; no cache was placed for commit {commit}", path.display());
    match discard {
        Some((copy, error)) => format!("{line}; could not remove the copy it lets go either, {}: {error}", copy.display()),
        None => line,
    }
}

#[cfg(test)]
#[path = "unplaced_line_tests.rs"]
mod tests;
