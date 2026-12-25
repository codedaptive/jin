pub(super) fn fault_ending(text: &str) -> String {
    match text.rsplit_once('\n') {
        Some((head, last)) => format!("{head}\ncjin: {last}"),
        None => format!("cjin: {text}"),
    }
}

#[cfg(test)]
#[path = "fault_ending_tests.rs"]
mod tests;
