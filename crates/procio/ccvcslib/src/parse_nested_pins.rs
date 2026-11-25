//! `parse_nested_pins`: the nested repositories in `git ls-files -z -s` output, with the revisions they pin.

use super::parse_index_records::parse_index_records;
use super::{NestedPin, Revision, VcsError};
use std::collections::BTreeMap;

/// Each path of the records `parse_index_records` reads from `stdout` whose mode is `160000` (a gitlink: a nested
/// repository), with the revision its object names, sorted by path, each once. An unmerged path appears once per
/// stage; it keeps the object of stage 0, else of its lowest stage. Failed for any record `parse_index_records`
/// refuses (no tab, not three non-empty header fields, an empty path), or a gitlink whose path is not UTF-8, naming
/// the record: an answer that cannot be read whole is not given in part. Reads the listing as Tensile's runners read
/// it for an index's nested repositories.
pub(crate) fn parse_nested_pins(stdout: &[u8]) -> Result<Vec<NestedPin>, VcsError> {
    // Each path's (stage, object) kept so far; stages are one digit, so text order is number order.
    let mut staged: BTreeMap<String, (String, String)> = BTreeMap::new();
    for record in parse_index_records(stdout)? {
        if record.mode != "160000" {
            continue;
        }
        let path = String::from_utf8(record.path).map_err(|error| {
            let path = String::from_utf8_lossy(error.as_bytes());
            let line = format!("{} {} {}\t{path}", record.mode, record.object, record.stage);
            VcsError::Failed(format!("the index record {line} has a path that is not UTF-8").into())
        })?;
        if staged.get(&path).is_none_or(|(kept, _)| record.stage < *kept) {
            staged.insert(path, (record.stage, record.object));
        }
    }
    Ok(staged.into_iter().map(|(path, (_, object))| NestedPin { path, revision: Revision(object) }).collect())
}
