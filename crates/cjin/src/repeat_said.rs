pub(crate) fn repeat_said(line: &str) -> String {
    format!("{line} Repeat the same command.")
}

#[cfg(test)]
#[path = "repeat_said_tests.rs"]
mod tests;
