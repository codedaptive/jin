use crate::{failure::Failure, missing_record_line::missing_record_line, unread::Unread};

pub(crate) fn missing_record_lines(node: &str, failed: &[(String, Failure)], unread: &[Unread]) -> Vec<String> {
    unread.iter()
        .filter(|unread| failed.iter().any(|(test, failure)| *test == unread.test && failure.outcome == "unreadable"))
        .flat_map(|unread| &unread.records)
        .map(|reasons| missing_record_line(node, &reasons.join("; ")))
        .collect()
}

#[cfg(test)]
#[path = "missing_record_lines_tests.rs"]
mod tests;
