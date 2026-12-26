pub(crate) fn special_path(path: &std::path::Path) -> bool {
    std::fs::metadata(path).is_ok_and(|meta| cjin_rows::special_kind(&meta))
}
