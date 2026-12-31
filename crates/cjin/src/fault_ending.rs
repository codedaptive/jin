pub(crate) fn fault_ending(held: Option<String>, text: &str) -> String {
    let (head, last) = match text.rsplit_once('\n') {
        Some((head, last)) => (Some(head), last),
        None => (None, text),
    };
    held.as_deref().into_iter().chain(head).chain([format!("cjin: {last}").as_str()]).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
#[path = "fault_ending_tests.rs"]
mod tests;
