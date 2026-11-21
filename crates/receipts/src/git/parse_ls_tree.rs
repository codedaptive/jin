use super::{path_string, TreeEntry};
use crate::entries::EntriesError;

/// The records of `git ls-tree -r -z --full-tree <rev>`, in git's order: each `<mode> SP <type> SP <oid> TAB <path>
/// NUL`. With `-z` the path is git's bytes unquoted, so the first tab ends the header. A record without a tab, three
/// header fields or a path is `BadOutput`; a path that is not UTF-8 is `NotUtf8Path`.
pub(crate) fn parse_ls_tree(stdout: &[u8]) -> Result<Vec<TreeEntry>, EntriesError> {
    stdout.split(|byte| *byte == 0).filter(|record| !record.is_empty()).map(record).collect()
}

fn record(bytes: &[u8]) -> Result<TreeEntry, EntriesError> {
    let bad = || EntriesError::BadOutput(format!("ls-tree record {:?}", String::from_utf8_lossy(bytes)));
    let tab = bytes.iter().position(|byte| *byte == b'\t').ok_or_else(bad)?;
    let (header, path) = (&bytes[..tab], &bytes[tab + 1..]);
    let header = std::str::from_utf8(header).map_err(|_| bad())?;
    let [mode, _kind, oid] = header.split(' ').collect::<Vec<_>>()[..] else { return Err(bad()) };
    if mode.is_empty() || oid.is_empty() || path.is_empty() {
        return Err(bad());
    }
    Ok(TreeEntry { mode: mode.to_owned(), oid: oid.to_owned(), path: path_string(path)? })
}
