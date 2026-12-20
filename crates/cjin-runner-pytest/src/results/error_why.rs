pub(super) fn error_why(output: &str) -> String {
    output.lines().rev().find_map(|line| {
        let text = line.strip_prefix('E')?.strip_prefix(char::is_whitespace)?.trim();
        (!text.is_empty()).then_some(text)
    }).unwrap_or("pytest reported an error; see the output").to_owned()
}

#[cfg(test)]
#[path = "error_why_tests.rs"]
mod tests;
