//! path_selects: whether a path a call names reaches a check's cover (spec s6).
use checks::{in_cover, Check};

/// True when the repository-relative `path` reaches `check`'s cover: when a file of `tracked` at or under `path` is
/// one `checks::in_cover` covers, with `package` (a package cover's paths, as `selection_cover` gives them) and the
/// pinning files of the check's runner (`runners::pinning_files_for`). A folder holding a covered file reaches its
/// check; a path holding only never-covered files (`checks::is_never_covered`, spec s4) or the check's own results
/// file reaches none.
pub fn path_selects(check: &Check, package: &[String], tracked: &[String], path: &str) -> bool {
    let pins = runners::pinning_files_for(check.runner.as_deref());
    tracked.iter().any(|file| is_at_or_under(file, path) && in_cover(file, check, package, pins))
}

/// `file` is `path` or lies under it, matched on whole segments.
fn is_at_or_under(file: &str, path: &str) -> bool {
    file.strip_prefix(path).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}
