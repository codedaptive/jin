/// Whether `path` is listed by `under`: `None` lists everything; otherwise some item covers it, read as
/// `checks::cover_item_covers` reads a cover item (a path covers itself and what is under it, `.` the whole
/// repository; a glob covers what it matches and everything under a folder it matches). A trailing `/` on an item
/// is ignored.
pub(crate) fn is_under(path: &str, under: Option<&[String]>) -> bool {
    let Some(prefixes) = under else { return true };
    prefixes.iter().any(|prefix| checks::cover_item_covers(prefix.trim_end_matches('/'), path))
}
