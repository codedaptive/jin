pub(crate) fn fault_line(line: &str) -> bool {
    line.starts_with("tool fault:")
}
