use cjin_rows::{cut_marker, CUT_SIDE};
use std::borrow::Cow;

pub fn output_cut(output: &str) -> Cow<'_, str> {
    if output.len() <= 2 * CUT_SIDE {
        return Cow::Borrowed(output);
    }
    let mut chars = output.char_indices();
    let Some((head_end, _)) = chars.nth(CUT_SIDE) else { return Cow::Borrowed(output) };
    let Some((tail_start, _)) = chars.nth_back(CUT_SIDE - 1) else { return Cow::Borrowed(output) };
    let cut = output[head_end..tail_start].chars().count();
    Cow::Owned(format!("{}{}{}", &output[..head_end], cut_marker(cut), &output[tail_start..]))
}

#[cfg(test)]
#[path = "output_cut_tests.rs"]
mod tests;
