use super::manifest_entries::manifest_entries;

/// Whether the package whose Cargo.toml text is `manifest` has a library target, `lib_rs` being whether its
/// `src/lib.rs` exists: Some(true) when the manifest has a `[lib]` table, or `lib_rs` and no `autolib = false` in
/// `[package]` (cargo finds `src/lib.rs` itself unless told not to); Some(false) otherwise.
/// None, unsure, when there is no manifest, or it has no `[package]` table (a virtual workspace, where the package a
/// run tests is not known), or the reading cannot be certain: a reach run must never run less than the whole run
/// (S-122), and `--lib` decides whether the library's unit tests run, so a guess either way is wrong. None also when
/// the manifest is a workspace's too (a `[workspace]` or `[workspace.*]` table): `-p`, `default-members` or a bare
/// `cargo test` there can test a member package whose manifest and source were not read. And None when `[lib]` has a
/// `path` key: the library's source can then lie outside `src`, where the caller looks for doc tests.
/// The manifest is read by `manifest_entries` (unsure of what it says); of what it gives, this reads table headers,
/// `[package]`'s `autolib` key and `[lib]`'s `path` key, and is unsure of a top-level key starting `package`, `lib` or
/// `workspace` (a dotted key or inline table that sets the same tables); an `autolib` value other than `true` or
/// `false`, or a key in `[package]` that holds `autolib` in any other spelling; a key in `[lib]` that holds `path`.
pub(crate) fn package_lib(manifest: Option<&str>, lib_rs: bool) -> Option<bool> {
    let (mut package, mut lib, mut autolib) = (false, false, true);
    for (table, key, value) in manifest_entries(manifest?)? {
        let bare = key.trim_start_matches(['"', '\'']);
        match (table.as_str(), key.as_str()) {
            ("workspace", _) => return None,
            (table, _) if table.starts_with("workspace.") => return None,
            ("", _) if ["package", "lib", "workspace"].iter().any(|name| bare.starts_with(name)) => return None,
            ("package", "") => package = true,
            ("lib", "") => lib = true,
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
