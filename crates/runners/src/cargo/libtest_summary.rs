pub(crate) fn libtest_summary(line: &str) -> Option<(u64, u64)> {
    let line = line.trim();
    let prefixed = line.strip_prefix("test result:");
    if prefixed.is_none() && !matches!(line.split_whitespace().next()?, "ok." | "FAILED.") {
        return None;
    }
    let words: Vec<&str> = prefixed.unwrap_or(line).split_whitespace().collect();
    let count = |label: &str| {
        words
            .windows(2)
            .filter(|pair| pair[1].trim_end_matches([';', ',', '.']) == label)
            .find_map(|pair| pair[0].parse::<u64>().ok())
    };
    let failed = count("failed");
    if prefixed.is_none() && failed.is_none() {
        return None;
    }
    Some((count("passed")?, failed.unwrap_or(0)))
}
