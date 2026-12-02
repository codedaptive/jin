//! `index_ids`: the git index's object id for each path, from `git ls-files -z -s`, read for a git folder's
//! skip-worktree paths.

use std::collections::BTreeMap;

/// Each path in `listing`, the output of `git ls-files -z -s`, with the object id of its first record. Records are
/// `<mode> SP <object> SP <stage> TAB <path>`, each ended by a NUL (a path may hold a newline, which `-z` keeps); an
/// empty record is dropped. git prints an unmerged path once per stage in ascending order, so the first record is
/// the lowest stage, the one `tracked_entries` takes a path's kind from. A record without a TAB, a header that is
/// not three non-empty fields, an empty path or a path that is not UTF-8 is an error naming the record.
pub(crate) fn index_ids(listing: &[u8]) -> Result<BTreeMap<String, String>, String> {
    let mut ids = BTreeMap::new();
    for record in listing.split(|&byte| byte == 0).filter(|record| !record.is_empty()) {
        let (path, id) = read_record(record)?;
        ids.entry(path).or_insert(id);
    }
    Ok(ids)
}

/// One record's path and object id.
fn read_record(record: &[u8]) -> Result<(String, String), String> {
    let shown = || String::from_utf8_lossy(record).into_owned();
    let tab = record
        .iter()
        .position(|&byte| byte == b'\t')
        .ok_or_else(|| format!("an index record has no TAB: {:?}", shown()))?;
    let header = std::str::from_utf8(&record[..tab])
        .map_err(|_| format!("an index record's header is not UTF-8: {:?}", shown()))?;
    let [mode, id, stage] = header.split(' ').collect::<Vec<_>>()[..] else {
        return Err(format!("an index record's header is not mode, object id and stage: {:?}", shown()));
    };
    if mode.is_empty() || id.is_empty() || stage.is_empty() {
        return Err(format!("an index record's header has an empty field: {:?}", shown()));
    }
    let path = &record[tab + 1..];
    if path.is_empty() {
        return Err(format!("an index record has no path: {:?}", shown()));
    }
    let path = String::from_utf8(path.to_vec()).map_err(|_| format!("an index path is not UTF-8: {:?}", shown()))?;
    Ok((path, id.to_owned()))
}
