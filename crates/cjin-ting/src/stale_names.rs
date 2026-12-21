use std::collections::BTreeSet;

pub fn stale_names(detail: &str) -> Option<Vec<String>> {
    let (required, list) = match detail.strip_prefix("pending: ") {
        Some(list) => (1, list),
        None => {
            let (heading, list) = detail.split_once(" on disk from the index: ")?;
            (heading.split_whitespace().next()?.parse::<usize>().ok()?, list)
        }
    };
    let names = list.split(", ");
    let mut distinct = BTreeSet::new();
    for name in names.clone() {
        if name.is_empty() || name.strip_prefix('+').and_then(|s| s.strip_suffix(" more"))
            .is_some_and(|count| !count.is_empty() && count.bytes().all(|b| b.is_ascii_digit()))
        {
            return None;
        }
        distinct.insert(name);
    }
    (distinct.len() >= required).then(|| names.map(str::to_owned).collect())
}
