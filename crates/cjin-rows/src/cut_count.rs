use crate::cut_side::CUT_SIDE;
use crate::marker_ends::MARKER_ENDS;

pub fn cut_count(text: &str) -> Option<u64> {
    let mut middle = text.chars();
    middle.nth(CUT_SIDE - 1)?;
    middle.nth_back(CUT_SIDE - 1)?;
    let (head, tail) = MARKER_ENDS;
    let digits = middle.as_str().strip_prefix(head)?.strip_suffix(tail)?;
    if digits.starts_with('+') || (digits.len() > 1 && digits.starts_with('0')) {
        return None;
    }
    digits.parse().ok()
}

#[cfg(test)]
#[path = "cut_count_tests.rs"]
mod tests;
