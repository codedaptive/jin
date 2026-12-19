pub fn skip<F, I, E>(outcome: &str, output: F) -> Result<bool, E>
where
    F: FnOnce() -> Result<I, E>,
    I: IntoIterator,
    I::Item: AsRef<str>,
{
    match outcome {
        "skipped" => Ok(true),
        "error" => Ok(output()?.into_iter().any(|text| {
            let text = text.as_ref();
            text.contains("the test was skipped when run") || pytest_skip(text) || cargo_ignored(text)
        })),
        _ => Ok(false),
    }
}

const NOT_ONE: &str = "the runner did not run exactly one test: ";

fn pytest_skip(text: &str) -> bool {
    let summary = text.lines().rev()
        .find_map(|line| match line.strip_prefix(NOT_ONE) {
            Some(rest) => Some(rest),
            None => line.contains(" in ").then_some(line),
        }.filter(|line| line.starts_with(|c: char| c.is_ascii_digit() || c == '=')));
    let Some(line) = summary else { return false };
    let tokens: Vec<_> = line.split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '='))
        .filter(|word| !word.is_empty()).collect();
    let mut skipped = false;
    for pair in tokens.windows(2).filter(|pair| pair[0].parse::<u32>().is_ok_and(|n| n > 0)) {
        match pair[1] {
            "skipped" => skipped = true,
            "passed" | "failed" | "error" | "errors" | "xfailed" | "xpassed" => return false,
            _ => (),
        }
    }
    skipped
}

fn cargo_ignored(text: &str) -> bool {
    let summary = text.lines().rev()
        .map(|line| line.strip_prefix(NOT_ONE).unwrap_or(line).trim_start())
        .find(|line| line.starts_with("test result:"));
    let Some(line) = summary else { return false };
    let tokens: Vec<_> = line.split(|c: char| c.is_whitespace() || matches!(c, ',' | ';'))
        .filter(|word| !word.is_empty()).collect();
    let count = |word: &str| tokens.windows(2).filter(|pair| pair[1] == word)
        .filter_map(|pair| pair[0].parse::<u32>().ok()).sum::<u32>();
    count("ignored") > 0 && count("passed") == 0 && count("failed") == 0
}

#[cfg(test)]
#[path = "skip_tests.rs"]
mod tests;
