pub fn cut_count(text: &str) -> Option<u64> {
    let (start, _) = text.char_indices().nth(32_768)?;
    let rest = text[start..].strip_prefix("\n[jin: ")?;
    let suffix = rest.trim_start_matches(|c: char| c.is_ascii_digit());
    if !suffix.starts_with(" characters cut]\n") {
        return None;
    }
    rest[..rest.len() - suffix.len()].parse().ok()
}

#[cfg(test)]
use crate::output_cut;
#[cfg(test)]
#[path = "cut_count_tests.rs"]
mod tests;
