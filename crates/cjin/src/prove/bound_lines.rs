pub(super) fn bound_lines(text: &str) -> (Vec<&str>, Vec<&str>) {
    text.split_once(':')
        .filter(|(tag, _)| tag.parse::<u8>().is_ok())
        .map_or(text, |(_, detail)| detail)
        .lines()
        .partition(|line| line.starts_with("tool fault:"))
}
