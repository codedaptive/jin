/// Whether `path` is listed by `under`: `None` lists everything; otherwise some prefix is `.` (the whole
/// repository), equals `path`, or is a folder `path` is inside (`src` lists `src/a.rs`, never `srcx/a.rs`). A
/// trailing `/` on a prefix is ignored.
pub(crate) fn is_under(path: &str, under: Option<&[String]>) -> bool {
    let Some(prefixes) = under else { return true };
    prefixes.iter().map(|prefix| prefix.trim_end_matches('/')).any(|prefix| {
        prefix == "." || path.strip_prefix(prefix).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    })
}
