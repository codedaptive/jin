use std::borrow::Cow;

pub(super) const HALF: usize = 32_768;

pub fn cut_output(text: &str) -> Cow<'_, str> {
    let mut middle = text.chars();
    if text.len() <= 2 * HALF || middle.nth(HALF - 1).is_none() {
        return Cow::Borrowed(text);
    }
    let head = &text[..text.len() - middle.as_str().len()];
    middle.nth_back(HALF - 1);
    if middle.as_str().is_empty() {
        return Cow::Borrowed(text);
    }
    let tail = &text[head.len() + middle.as_str().len()..];
    let removed = middle.count();
    Cow::Owned(format!("{head}\n[jin: {removed} characters cut]\n{tail}"))
}

#[cfg(test)]
#[path = "cut_output_tests.rs"]
mod tests;
