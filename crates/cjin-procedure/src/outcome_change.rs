fn word(outcome: &str) -> &str {
    match outcome {
        "fail" => "failure",
        "disputed" => "dispute",
        other => other,
    }
}

pub(crate) fn outcome_change(test: &str, was: &str, now: &str, because: &str) -> Option<String> {
    (was == "not known" || was != now).then(|| format!("{test}: was {}, now {} (full run: {because}).", word(was), word(now)))
}

#[cfg(test)]
#[path = "outcome_change_tests.rs"]
mod tests;
