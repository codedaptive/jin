pub(crate) fn filter_name(test: &str) -> String {
    let split = match test.strip_prefix("-[").and_then(|inner| inner.strip_suffix(']')) {
        Some(inner) => inner.split_once(' '),
        None => test.rsplit_once('.'),
    };
    split.map_or_else(|| test.to_string(), |(class, method)| format!("{class}/{method}"))
}
