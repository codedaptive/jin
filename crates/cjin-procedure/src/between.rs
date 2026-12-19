pub(crate) fn between(root: &str, file: &str) -> Vec<String> {
    let rest = if root.is_empty() { file } else { file.strip_prefix(root).map_or(file, |r| r.trim_start_matches('/')) };
    let mut out = vec![root.to_string()];
    let mut at = root.to_string();
    for part in rest.split('/').filter(|p| !p.is_empty()) {
        at = cjin_cases::path_join(&at, part);
        out.push(at.clone());
    }
    out
}
