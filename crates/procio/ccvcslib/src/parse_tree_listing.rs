//! `parse_tree_listing`: the records of `git ls-tree -r -z` as revision entries.

use super::kind_of_mode::kind_of_mode;
use super::{RevisionEntry, VcsError};

/// The records of `git ls-tree -r -z --full-tree <revision>`, in git's order: each `<mode> SP <type> SP <id> TAB
/// <path> NUL`. With `-z` the path is git's bytes unquoted, so the first tab ends the header. A record without a tab,
/// three header fields or a path is Failed naming the record; so is a path that is not UTF-8, since a lossy path
/// would name a different file, and so is a mode other than 100644, 100755, 120000 or 160000 (`kind_of_mode` gives
/// None): git writes only these four modes, so its listings print them for every entry git wrote; a tree or index
/// another tool wrote can hold another mode, and this fails on it.
pub(crate) fn parse_tree_listing(stdout: &[u8]) -> Result<Vec<RevisionEntry>, VcsError> {
    stdout.split(|byte| *byte == 0).filter(|record| !record.is_empty()).map(entry).collect()
}

/// One record as its entry.
fn entry(bytes: &[u8]) -> Result<RevisionEntry, VcsError> {
    let bad = || VcsError::Failed(format!("ls-tree record {:?}", String::from_utf8_lossy(bytes)).into());
    let tab = bytes.iter().position(|byte| *byte == b'\t').ok_or_else(bad)?;
    let header = std::str::from_utf8(&bytes[..tab]).map_err(|_| bad())?;
    let path = std::str::from_utf8(&bytes[tab + 1..]).map_err(|_| bad())?;
    let [mode, _kind, id] = header.split(' ').collect::<Vec<_>>()[..] else { return Err(bad()) };
    if id.is_empty() || path.is_empty() {
        return Err(bad());
    }
    kind_of_mode(mode).ok_or_else(bad)?;
    Ok(RevisionEntry { mode: mode.to_owned(), id: id.to_owned(), path: path.to_owned() })
}
