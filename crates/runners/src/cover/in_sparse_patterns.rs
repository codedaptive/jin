//! `in_sparse_patterns`: whether a jj workspace's sparse patterns check a path out.

/// Whether `patterns` (as `jj sparse list` prints them, `/`-separated) check out `path`, a repository-relative path
/// with `/` between its parts. jj reads a pattern as a path prefix by whole components: `.` is the whole repository,
/// and a pattern `a` checks out `a` itself and everything under `a/`, but not `ab/g` nor `a.txt`. No patterns check
/// out nothing.
pub(crate) fn in_sparse_patterns(path: &str, patterns: &[String]) -> bool {
    patterns.iter().any(|pattern| {
        pattern == "." || pattern == path || path.strip_prefix(pattern.as_str()).is_some_and(|rest| rest.starts_with('/'))
    })
}
