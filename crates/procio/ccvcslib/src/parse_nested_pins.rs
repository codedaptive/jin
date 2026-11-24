//! `parse_nested_pins`: the nested repositories in `git ls-files -z -s` output, with the revisions they pin.

use super::{NestedPin, Revision, VcsError};
use std::collections::BTreeMap;

/// Each path of the NUL-separated `<mode> <object> <stage>\t<path>` records in `stdout` whose mode is `160000` (a
/// gitlink: a nested repository), with the revision its object names, sorted by path, each once. An unmerged path
/// appears once per stage; it keeps the object of stage 0, else of its lowest stage. Failed, naming the record, for
/// a record with no tab or without its three fields, or a gitlink whose path is not UTF-8: an answer that cannot be
/// read whole is not given in part. Reproduces Tensile's runners `parse_gitlinks`
/// (crates/runners/src/cover/parse_gitlinks.rs).
pub(crate) fn parse_nested_pins(stdout: &[u8]) -> Result<Vec<NestedPin>, VcsError> {
    // Each path's (stage, object) kept so far; stages are one digit, so text order is number order.
    let mut staged: BTreeMap<String, (String, String)> = BTreeMap::new();
    for record in stdout.split(|byte| *byte == 0).filter(|record| !record.is_empty()) {
        let failed = |why: &str| VcsError::Failed(format!("the index record {} {why}", String::from_utf8_lossy(record)));
        let at = record.iter().position(|byte| *byte == b'\t').ok_or_else(|| failed("has no tab"))?;
        let (meta, path) = (&record[..at], &record[at + 1..]);
        let fields: Vec<&str> = std::str::from_utf8(meta).map(|meta| meta.split(' ').collect()).unwrap_or_default();
        let [mode, object, stage] = fields[..] else {
            return Err(failed("does not have a mode, object and stage"));
        };
        if mode != "160000" {
            continue;
        }
        let path = std::str::from_utf8(path).map_err(|_| failed("has a path that is not UTF-8"))?;
        if staged.get(path).is_none_or(|(kept, _)| stage < kept.as_str()) {
            staged.insert(path.to_owned(), (stage.to_owned(), object.to_owned()));
        }
    }
    Ok(staged.into_iter().map(|(path, (_, object))| NestedPin { path, revision: Revision(object) }).collect())
}
