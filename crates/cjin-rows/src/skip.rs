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

fn cargo_ignored(text: &str) -> bool {
    let mut ignored = 0;
    let mut running = 0;
    let mut tests = 0;
    let mut lines = 0;
    for raw in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
        lines += 1;
        let line = raw.strip_prefix(NOT_ONE).unwrap_or(raw).trim_start();
        if let Some(result) = line.strip_prefix("test result:") {
            let result = result.trim_start();
            let mut fields = result.strip_prefix("ok.").unwrap_or(result).split(';').map(str::trim);
            match (fields.next(), fields.next(), fields.next()) {
                (Some("0 passed"), Some("0 failed"), Some("1 ignored")) => ignored += 1,
                (Some("0 passed"), Some("0 failed"), Some("0 ignored")) => (),
                _ => return false,
            }
        } else if let Some(count) = line.strip_prefix("running ") {
            match count.split_once(' ') {
                Some(("1", "test" | "tests")) => running += 1,
                Some((n, "test" | "tests")) if n != "0" => return false,
                _ => (),
            }
        } else if let Some(test) = line.strip_prefix("test ") {
            match test.split_once(" ... ") {
                Some((name, "ignored")) if !name.trim().is_empty() => tests += 1,
                Some(_) => return false,
                None => (),
            }
        }
    }
    match (ignored, tests, running, lines) {
        (1, 0..=1, 0..=1, _) => true,
        (0, 1, 0, 1) => text.trim_start().starts_with("test "),
        _ => false,
    }
}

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

#[cfg(test)]
#[path = "skip_tests.rs"]
mod tests;
