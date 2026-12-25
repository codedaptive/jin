pub(crate) fn exe_digest() -> Option<String> {
    std::env::current_exe()
        .and_then(std::fs::File::open)
        .and_then(cjin_rows::exe_digest)
        .ok()
}
