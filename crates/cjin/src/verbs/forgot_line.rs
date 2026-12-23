pub(super) fn forgot_line(test: &str, count: usize) -> String {
    match count {
        0 => format!("{test} has no result on this tree; nothing to forget."),
        1 => format!("forgot 1 observation of {test}."),
        _ => format!("forgot {count} observations of {test}."),
    }
}

#[cfg(test)]
#[path = "forgot_line_tests.rs"]
mod tests;
