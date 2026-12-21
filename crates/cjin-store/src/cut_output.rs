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
    let mut kept = String::new();
    for line in middle.as_str().lines().filter(|line| skip_candidate(line)) {
        kept.push_str(line);
        kept.push('\n');
    }
    let removed = middle.count().saturating_sub(kept.chars().count());
    if removed == 0 {
        return Cow::Borrowed(text);
    }
    let cut = format!("{head}\n[jin: {removed} characters cut]\n{kept}{tail}");
    let skip = |output: &str| cjin_rows::skip("error", || Ok::<_, std::convert::Infallible>([output]));
    if skip(&cut) != skip(text) {
        return Cow::Borrowed(text);
    }
    Cow::Owned(cut)
}

fn skip_candidate(line: &str) -> bool {
    let stripped = line.strip_prefix("the runner did not run exactly one test: ");
    let summary = stripped.unwrap_or(line);
    line.contains("the test was skipped when run")
        || summary.trim_start().starts_with("test result:")
        || ((stripped.is_some() || line.contains(" in "))
            && summary.starts_with(|c: char| c.is_ascii_digit() || c == '='))
}

#[cfg(test)]
#[path = "cut_output_tests.rs"]
mod tests;
