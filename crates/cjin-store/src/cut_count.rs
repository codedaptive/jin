use crate::side::SIDE;

pub fn cut_count(text: &str) -> Option<u64> {
    let mut middle = text.chars();
    middle.nth(SIDE - 1)?;
    middle.nth_back(SIDE - 1)?;
    let digits = middle.as_str().strip_prefix("\n[jin: ")?.strip_suffix(" characters cut]\n")?;
    if digits.starts_with('+') || (digits.len() > 1 && digits.starts_with('0')) {
        return None;
    }
    digits.parse().ok()
}

#[cfg(test)]
#[path = "cut_count_tests.rs"]
mod tests;
