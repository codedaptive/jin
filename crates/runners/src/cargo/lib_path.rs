use super::manifest_entries::manifest_entries;

pub(crate) fn lib_path(manifest: &str) -> Option<Option<String>> {
    let mut path = None;
    for (table, key, value) in manifest_entries(manifest)? {
        match (table.as_str(), key.as_str()) {
            ("", key) if key.trim_start_matches(['"', '\'']).starts_with("lib") => return None,
            ("lib", "path") => path = Some(plain_path(&value)?),
            ("lib", key) if key.contains("path") => return None,
            _ => {}
        }
    }
    Some(path)
}

fn plain_path(value: &str) -> Option<String> {
    let quote = value.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    let text = value.strip_prefix(quote)?.strip_suffix(quote)?;
    (!text.contains([quote, '\\'])).then(|| text.to_string())
}
