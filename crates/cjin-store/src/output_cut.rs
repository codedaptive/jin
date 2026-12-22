use std::borrow::Cow;

pub fn output_cut(output: &str) -> Cow<'_, str> {
    const SIDE: usize = 32_768;
    if output.len() <= 2 * SIDE {
        return Cow::Borrowed(output);
    }
    let mut chars = output.char_indices();
    let Some((head_end, _)) = chars.nth(SIDE) else { return Cow::Borrowed(output) };
    let Some((tail_start, _)) = chars.nth_back(SIDE - 1) else { return Cow::Borrowed(output) };
    let cut = output[head_end..tail_start].chars().count();
    Cow::Owned(format!("{}\n[jin: {cut} characters cut]\n{}", &output[..head_end], &output[tail_start..]))
}

#[cfg(test)]
#[path = "output_cut_tests.rs"]
mod tests;
