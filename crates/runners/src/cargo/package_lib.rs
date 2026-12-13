use super::manifest_entries::manifest_entries;

pub(crate) fn package_lib(manifest: Option<&str>, lib_rs: bool) -> Option<bool> {
    let (mut package, mut lib, mut autolib) = (false, false, true);
    for (table, key, value) in manifest_entries(manifest?)? {
        let bare = key.trim_start_matches(['"', '\'']);
        match (table.as_str(), key.as_str()) {
            ("workspace", _) => return None,
            (table, _) if table.starts_with("workspace.") => return None,
            ("", _) if ["package", "lib", "workspace"].iter().any(|name| bare.starts_with(name)) => return None,
            ("package", "") => package = true,
            ("lib", "" | "path") => lib = true,
            ("package", "autolib") => autolib = boolean(&value)?,
            ("package", key) if key.contains("autolib") => return None,
            ("lib", key) if key.contains("path") => return None,
            _ => {}
        }
    }
    package.then_some(lib || (lib_rs && autolib))
}

/// A TOML boolean, or None for any other value.
fn boolean(value: &str) -> Option<bool> {
    match value {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}
