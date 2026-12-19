pub(super) fn enclosing(root: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut at = root;
    while !at.is_empty() {
        at = at.rsplit_once('/').map_or("", |(up, _)| up);
        out.push(at.to_string());
    }
    out
}
