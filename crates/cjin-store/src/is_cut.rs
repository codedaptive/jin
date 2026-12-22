pub(crate) fn is_cut(text: &str) -> bool {
    let Some((start, '\n')) = text.char_indices().nth(32_768) else { return false };
    let Some(rest) = text[start..].strip_prefix("\n[jin: ") else { return false };
    let suffix = rest.trim_start_matches(|c: char| c.is_ascii_digit());
    suffix.len() < rest.len() && suffix.starts_with(" characters cut]\n")
}

#[cfg(test)]
#[path = "is_cut_tests.rs"]
mod tests;
