use crate::{failure::Failure, unread::Unread};

pub(crate) fn missing_record_lines(node: &str, failed: &[(String, Failure)], unread: &[Unread]) -> Vec<String> {
    unread.iter()
        .filter(|unread| failed.iter().any(|(test, failure)| *test == unread.test && failure.outcome == "unreadable"))
        .flat_map(|unread| &unread.records)
        .map(|reasons| format!(
            "{node}: a stored record cannot be read ({}); it is missing, so {node} is not proven.", reasons.join("; "),
        ))
        .collect()
}

#[cfg(test)]
#[path = "missing_record_lines_tests.rs"]
mod tests;
