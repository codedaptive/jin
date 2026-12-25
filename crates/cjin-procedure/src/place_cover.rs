pub(crate) fn place_cover<'a>(id: &'a str, paths: &'a [String]) -> impl Fn(&str) -> bool + 'a {
    move |path| id == cjin_nodes::ROOT || crate::scope::within(paths, path)
}
