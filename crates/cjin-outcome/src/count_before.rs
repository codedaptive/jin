pub(crate) fn count_before(line: &str, word: &str) -> u32 {
    let tokens: Vec<&str> =
        line.split(|c: char| c.is_whitespace() || c == ',' || c == ';' || c == '=').filter(|t| !t.is_empty()).collect();
    tokens.windows(2).filter(|w| w[1] == word).filter_map(|w| w[0].parse::<u32>().ok()).sum()
}
