pub fn source_key(runner: &str, path: &str) -> String {
    format!("{runner}:{}", cjin_rows::written_name(path))
}
