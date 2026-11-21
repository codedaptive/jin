use checks::Check;

/// The paths to list a check's covered entries under, from `bases` (a covers list, or the paths a package stands for)
/// plus the check's `also` paths, the file its command starts and the `pinning` paths the caller adds, sorted and
/// unique. `None` is the whole repository: any base of `.` covers everything.
pub(crate) fn cover_paths(bases: &[String], check: &Check, pinning: &[String]) -> Option<Vec<String>> {
    if bases.iter().any(|base| base == ".") {
        return None;
    }
    let mut listed: Vec<String> =
        bases.iter().chain(&check.also).chain(&check.starts).chain(pinning).cloned().collect();
    listed.sort();
    listed.dedup();
    Some(listed)
}
