pub(crate) fn missing_record_line(node: &str, reason: &str) -> String {
    format!("{node}: a stored record cannot be read ({reason}); it is missing, so {node} is not proven.")
}

#[cfg(test)]
#[path = "missing_record_line_tests.rs"]
mod tests;
