pub(crate) fn listing_failed(root: &str, code: Option<i32>, why: &str, output: &str) -> String {
    let reason = match code {
        Some(code) => format!("exit {code}"),
        None if why.is_empty() => "unclear".to_owned(),
        None => why.to_owned(),
    };
    let mut message = format!("Listing {root} failed ({reason})");
    if let Some(line) = output.trim_end().lines().next_back() {
        message.push_str(": ");
        message.push_str(line);
    }
    let tail: Vec<_> = output.lines().rev().take(20).collect();
    for line in tail.into_iter().rev() {
        message.push('\n');
        message.push_str(line);
    }
    message
}
