pub(crate) fn path_of(source: &str) -> Option<&str> {
    cjin_rows::read_name(source.split_once(':')?.1)
}
