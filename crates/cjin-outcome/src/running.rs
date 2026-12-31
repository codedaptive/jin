pub(crate) fn running(line: &str) -> bool {
    matches!(line.strip_prefix("running ").and_then(|s| s.split_once(' ')),
        Some((count, "test" | "tests")) if !count.is_empty() && count.bytes().all(|b| b.is_ascii_digit()))
}
