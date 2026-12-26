pub(crate) fn special_path(path: &std::path::Path) -> bool {
    std::fs::metadata(path).is_ok_and(|meta| cjin_rows::special_kind(&meta))
}

#[cfg(all(test, unix))]
#[path = "special_path_tests.rs"]
mod special_path_tests;
