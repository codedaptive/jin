pub(crate) fn finding_line(finding: &str) -> String {
    format!("finding: {finding}")
}

#[cfg(test)]
#[path = "finding_line_tests.rs"]
mod tests;
