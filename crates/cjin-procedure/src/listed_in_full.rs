pub(crate) fn listed_in_full<'a>(
    roots: impl IntoIterator<Item = (&'a str, &'a str)>,
    overlaps: impl Fn(&str) -> bool,
    listed: impl Fn(&str) -> bool,
) -> bool {
    roots.into_iter().filter(|(_, path)| overlaps(path))
        .all(|(runner, path)| listed(&format!("{runner}:{path}")))
}
