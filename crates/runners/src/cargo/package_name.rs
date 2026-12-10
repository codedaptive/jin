use super::manifest_entries::manifest_entries;

/// The name of the package whose Cargo.toml text is `manifest`: `[package]`'s `name` key, a plain quoted string
/// (`"root"` or `'root'`) of the characters a crate name holds (ASCII letters, digits, `-`, `_`). A reach run that
/// names a package (`-p`) narrows only when it names this one, since `-p` can also name a path dependency inside the
/// repository whose manifest and source were not read (S-122: never less than the whole run).
/// None, unsure, when the manifest cannot be read for certain (`manifest_entries`), has no such `name`, sets it any
/// other way (an inherited `name.workspace = true`, a quoted or dotted key, a top-level `package.name`), or its value
/// is not a plain string of those characters.
pub(crate) fn package_name(manifest: &str) -> Option<String> {
    let mut name = None;
    for (table, key, value) in manifest_entries(manifest)? {
        match (table.as_str(), key.as_str()) {
            ("", key) if key.trim_start_matches(['"', '\'']).starts_with("package") => return None,
            ("package", "name") => name = Some(plain_string(&value)?),
            ("package", key) if key.contains("name") => return None,
            _ => {}
        }
    }
    name
}

/// The text of a TOML string `value` quoted with `"` or `'`, when it is not empty and holds only a crate name's
/// characters (so no escape is left unread); None otherwise.
fn plain_string(value: &str) -> Option<String> {
    let text = ['"', '\''].into_iter().find_map(|quote| value.strip_prefix(quote)?.strip_suffix(quote))?;
    let crate_char = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    (!text.is_empty() && text.chars().all(crate_char)).then(|| text.to_string())
}
