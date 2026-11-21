use checks::{Check, Cover};

/// The paths to list a check's covered entries under, sorted and unique; `None` is the whole repository.
///
/// A `covers` list gives its paths plus the check's `also` paths, the file its command starts and the `pinning`
/// paths the caller adds. The whole repository and a package both give `None`: runners resolves packages to their
/// paths, not this function, and listing everything can only cover more, never less. A list holding `.` is the
/// whole repository too.
pub fn check_cover_paths(check: &Check, pinning: &[String]) -> Option<Vec<String>> {
    let Cover::Paths(paths) = &check.cover else {
        return None;
    };
    if paths.iter().any(|path| path == ".") {
        return None;
    }
    let mut listed: Vec<String> =
        paths.iter().chain(&check.also).chain(&check.starts).chain(pinning).cloned().collect();
    listed.sort();
    listed.dedup();
    Some(listed)
}
