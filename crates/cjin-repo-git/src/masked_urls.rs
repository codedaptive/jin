pub(crate) fn masked_urls(text: &str) -> String {
    let mut masked = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("://") {
        let (head, tail) = rest.split_at(at + 3);
        masked.push_str(head);
        let end = tail.find("://").unwrap_or(tail.len());
        rest = match tail[..end].rfind('@') {
            Some(user_end) => {
                masked.push_str("***");
                &tail[user_end..]
            }
            None => tail,
        };
    }
    masked.push_str(rest);
    masked
}
