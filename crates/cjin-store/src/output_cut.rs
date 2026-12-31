use crate::cut_output::HALF;

pub fn output_cut(text: &str) -> Option<u64> {
    let mut middle = text.chars();
    middle.nth(HALF - 1)?;
    middle.nth_back(HALF - 1)?;
    let digits = middle.as_str().strip_prefix("\n[jin: ")?.strip_suffix(" characters cut]\n")?;
    if digits.starts_with('+') || (digits.len() > 1 && digits.starts_with('0')) {
        return None;
    }
    digits.parse().ok()
}

#[cfg(test)]
#[path = "output_cut_tests.rs"]
mod tests;
