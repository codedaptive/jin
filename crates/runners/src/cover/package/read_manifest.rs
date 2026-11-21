//! `read_manifest`: the `Cargo.toml` of one folder, read from the folder's entries.

use receipts::{CoverEntry, EntryContent};
use toml::de::DeTable;

/// The `Cargo.toml` at the repository-relative `folder` (`""` is the top), parsed; `None` when git sees none there.
/// An error names the file and the fix when it is a link or a submodule rather than a file, is not UTF-8, or is
/// not valid TOML.
pub(crate) fn read_manifest<'a>(entries: &'a [CoverEntry], folder: &str) -> Result<Option<DeTable<'a>>, String> {
    let path = if folder.is_empty() { "Cargo.toml".to_owned() } else { format!("{folder}/Cargo.toml") };
    let Some(entry) = entries.iter().find(|entry| entry.path == path) else {
        return Ok(None);
    };
    let unreadable = |why: &str| format!("{path} {why}: name the paths in covers, or add them with also");
    let EntryContent::File { bytes, .. } = &entry.content else {
        return Err(unreadable("is a link or a submodule, not a file, so the package cover cannot read it"));
    };
    let text = std::str::from_utf8(bytes).map_err(|_| unreadable("is not UTF-8, so the package cover cannot read it"))?;
    match DeTable::parse(text) {
        Ok(table) => Ok(Some(table.into_inner())),
        Err(e) => Err(unreadable(&format!("is not valid TOML ({}), so the package cover cannot read it", e.message()))),
    }
}
