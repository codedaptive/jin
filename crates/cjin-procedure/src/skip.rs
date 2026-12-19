pub(crate) fn skip(outcome: &str, text: &str) -> bool {
    match outcome {
        "skipped" => true,
        "error" => text.contains("the test was skipped when run") || pytest_skip(text),
        _ => false,
    }
}

fn pytest_skip(text: &str) -> bool {
    let summary = text.lines().rev()
        .map(|line| line.strip_prefix("the runner did not run exactly one test: ").unwrap_or(line))
        .find(|line| line.contains(" in ") && line.starts_with(|c: char| c.is_ascii_digit() || c == '='));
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

#[cfg(test)]
#[path = "skip_tests.rs"]
mod tests;
