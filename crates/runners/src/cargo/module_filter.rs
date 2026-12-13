pub(crate) fn module_filter(path: &str) -> Option<String> {
    let mut parts: Vec<_> = path.strip_suffix(".rs")?.split('/').collect();
    if parts.last() == Some(&"mod") {
        parts.pop();
    }
    if parts.is_empty() || parts.contains(&"") {
        return None;
    }
    Some(format!("{}::", parts.join("::")))
}
