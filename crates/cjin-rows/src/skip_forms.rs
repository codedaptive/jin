pub(crate) fn skip_forms<F, I, E>(kind: Option<&str>, outcome: &str, test: &str, output: F) -> Result<bool, E>
where
    F: FnOnce() -> Result<I, E>,
    I: IntoIterator,
    I::Item: AsRef<str>,
{
    match outcome {
        "skipped" => Ok(true),
        "error" => Ok(output()?.into_iter().any(|text| {
            let text = text.as_ref();
            neutral_skip(text) || match kind {
                Some("pytest") => pytest_skip(text),
                Some("cargo") => cargo_ignored(text) || ignored_test(text, test),
                Some("swift") => text.contains(SKIPPED_WHEN_RUN),
                _ => false,
            }
        })),
        _ => Ok(false),
    }
}

const SKIPPED_WHEN_RUN: &str = "the test was skipped when run, so it proves nothing";
const NOT_ONE: &str = "the runner did not run exactly one test: ";

fn neutral_skip(text: &str) -> bool {
    text.lines().any(|line| line.strip_prefix(NOT_ONE) == Some("1 skipped"))
}

fn pytest_skip(text: &str) -> bool {
    let summary = text.lines().rev().filter_map(|line| line.strip_prefix(NOT_ONE))
        .find(|line| line.starts_with(|c: char| c.is_ascii_digit() || c == '='));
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
    let tokens: Vec<_> = text.lines()
        .filter_map(|line| line.strip_prefix(NOT_ONE))
        .map(str::trim_start)
        .filter(|line| line.starts_with("test result:"))
        .flat_map(|line| line.split(|c: char| c.is_whitespace() || matches!(c, ',' | ';')).filter(|word| !word.is_empty()))
        .collect();
    let count = |word: &str| tokens.windows(2).filter(|pair| pair[1] == word)
        .filter_map(|pair| pair[0].parse::<u32>().ok()).sum::<u32>();
    count("ignored") == 1 && count("passed") == 0 && count("failed") == 0
}

fn ignored_test(text: &str, test: &str) -> bool {
    let Some((_, expected)) = test.split_once("::") else { return false };
    text.lines()
        .filter_map(|line| line.trim().strip_prefix("test "))
        .filter_map(|rest| rest.split_once(" ... "))
        .any(|(name, status)| {
            name.trim() == expected && (status == "ignored" || status.starts_with("ignored, "))
        })
}
