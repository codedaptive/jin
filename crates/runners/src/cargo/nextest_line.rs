use crate::TestOutcome;

pub(crate) fn nextest_line(line: &str) -> Option<(String, String, TestOutcome, bool)> {
    let line = line.trim();
    let (word, rest) = line.split_once(' ')?;
    let (status, rest) = match word {
        "TRY" => after_word(rest)?.trim_start().split_once(' ')?,
        "FLAKY" => ("PASS", after_word(rest)?),
        _ => (word, rest),
    };
    let outcome = nextest_outcome(status)?;
    let after_time = rest.trim_start().strip_prefix('[')?.split_once(']')?.1;
    let mut words = after_time.split_whitespace().rev();
    let name = words.next()?;
    Some((words.next().unwrap_or("").to_string(), name.to_string(), outcome, word == "FLAKY"))
}

fn after_word(text: &str) -> Option<&str> {
    text.trim_start().split_once(' ').map(|(_, rest)| rest)
}

fn nextest_outcome(status: &str) -> Option<TestOutcome> {
    match status {
        "PASS" | "LEAK" => Some(TestOutcome::Passed),
        "FAIL" | "TIMEOUT" | "LEAK-FAIL" | "ABORT" => Some(TestOutcome::Failed),
        status if status.starts_with("SIG") => Some(TestOutcome::Failed),
        "SKIP" => Some(TestOutcome::Skipped),
        _ => None,
    }
}
