use serde_json::Value;

pub(crate) fn not_read_in_time<'a>(answer: &Value, read: &[(&'a str, &str)]) -> Option<Vec<&'a str>> {
    let Some(list) = answer.get("notReadInTime").filter(|list| !list.is_null()) else {
        return Some(Vec::new());
    };
    let names = list.as_array()?.iter().map(Value::as_str).collect::<Option<Vec<_>>>()?;
    let named = |name: &str, path: &str| names.contains(&name) || names.contains(&path);
    let late: Vec<_> = read.iter().copied()
        .filter(|&(name, path)| named(name, path) || names.iter().any(|parent| under(path, parent)))
        .collect();
    Some(late.iter().copied()
        .filter(|&(name, path)| named(name, path) || !late.iter().any(|&(_, parent)| under(path, parent)))
        .map(|(name, _)| name)
        .collect())
}

fn under(path: &str, parent: &str) -> bool {
    path.strip_prefix(parent).is_some_and(|rest| rest.starts_with('.'))
}
