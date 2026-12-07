//! `walk_folder`: every entry under a folder outside the repository, read from disk.
//!
//! It starts git, so it has no unit tests; tests/run_check proves it.

use std::path::Path;

use receipts::CoverEntry;

use super::read_entry::read_entry;

/// Every entry under `dir`, by its path relative to `dir` joined with `/`, sorted by path. Links are never followed: a
/// link is its target. A file keys by its exec bit and its bytes (an input outside the repository has no git id);
/// a folder that is the top of its own repository is one submodule entry with its commit and changes; a plain folder is
/// walked into. Empty folders add nothing, as git counts none either. An error names the path relative to `dir`.
pub(crate) fn walk_folder(dir: &Path) -> Result<Vec<CoverEntry>, String> {
    let mut entries = Vec::new();
    walk(dir, "", &mut entries)?;
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(entries)
}

/// Adds the entries under `dir`'s subfolder `rel` ("" for `dir` itself) to `entries`.
fn walk(dir: &Path, rel: &str, entries: &mut Vec<CoverEntry>) -> Result<(), String> {
    let shown = if rel.is_empty() { "." } else { rel };
    let cannot = |err: std::io::Error| format!("could not read {shown}: {err}");
    for child in std::fs::read_dir(dir.join(rel)).map_err(cannot)? {
        let name = child.map_err(cannot)?.file_name();
        let name = name.to_str().ok_or_else(|| format!("could not read {shown}: a name in it is not UTF-8"))?;
        let path = if rel.is_empty() { name.to_owned() } else { format!("{rel}/{name}") };
        match read_entry(dir, &path, None, None, None, None, false)? {
            Some(entry) => entries.push(entry),
            None => walk(dir, &path, entries)?,
        }
    }
    Ok(())
}
