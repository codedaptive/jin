pub(crate) fn test_line(line: &str) -> bool {
    line.starts_with("test ") && line.contains(" ...")
}
