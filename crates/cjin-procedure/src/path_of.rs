pub(crate) fn path_of(source: &str) -> &str {
    source.split_once(':').map_or(source, |(_, p)| p)
}
