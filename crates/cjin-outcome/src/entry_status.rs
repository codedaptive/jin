use crate::cargo_status::cargo_status;

pub(crate) fn entry_status(line: &str) -> Option<&'static str> {
    match line {
        _ if line.ends_with("FAILED") => Some("fail"),
        _ if line.ends_with("ok") => Some("pass"),
        _ if cargo_status(line.trim()) == Some("skipped") => Some("skipped"),
        _ => None,
    }
}

#[cfg(test)]
#[path = "entry_status_tests.rs"]
mod tests;
