pub fn named_files(detail: &str) -> Option<Vec<&str>> {
    let list = detail.strip_prefix("pending: ")
        .or_else(|| detail.split_once(" on disk from the index: ").map(|(_, list)| list))?;
    let names = list.split(", ");
    let truncated = names.clone().any(|name| {
        name.strip_prefix('+').and_then(|s| s.strip_suffix(" more"))
            .is_some_and(|count| !count.is_empty() && count.bytes().all(|b| b.is_ascii_digit()))
    });
    (!list.is_empty() && !truncated).then(|| names.collect())
}
