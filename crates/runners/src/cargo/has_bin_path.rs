use super::manifest_entries::manifest_entries;

pub(crate) fn has_bin_path(manifest: &str) -> bool {
    let Some(entries) = manifest_entries(manifest) else {
        return true;
    };
    entries.iter().any(|(table, key, _)| {
        (table == "bin" && key.contains("path"))
            || (table.is_empty() && key.trim_start_matches(['\'', '"']).starts_with("bin"))
    })
}
