//! `parse_gitlinks`: the declared submodules in `git ls-files -z -s` output, with the commits they pin.

use std::collections::BTreeMap;

/// Each path of the NUL-separated `<mode> <object> <stage>\t<path>` records in `stdout` whose mode is `160000` (a
/// gitlink: a declared submodule), with the commit its object names. An unmerged path appears once per stage; it
/// keeps the commit of stage 0, else of its lowest stage. A record with no tab or without its three fields, or a
/// gitlink whose path is not UTF-8, is an error naming it.
pub(crate) fn parse_gitlinks(stdout: &[u8]) -> Result<BTreeMap<String, String>, String> {
    let mut staged: BTreeMap<String, (String, String)> = BTreeMap::new();
    for record in stdout.split(|byte| *byte == 0).filter(|record| !record.is_empty()) {
        let shown = || String::from_utf8_lossy(record).into_owned();
        let tab = record.iter().position(|byte| *byte == b'\t');
        let (meta, path) = tab
            .map(|at| (&record[..at], &record[at + 1..]))
            .ok_or_else(|| format!("the index record {} has no tab", shown()))?;
        let fields: Vec<&str> = std::str::from_utf8(meta).map(|meta| meta.split(' ').collect()).unwrap_or_default();
        let [mode, object, stage] = fields[..] else {
            return Err(format!("the index record {} does not have a mode, object and stage", shown()));
        };
        if mode != "160000" {
            continue;
        }
        let path = std::str::from_utf8(path).map_err(|_| format!("the path {} is not UTF-8", shown()))?;
        if staged.get(path).is_none_or(|(kept, _)| stage < kept.as_str()) {
            staged.insert(path.to_owned(), (stage.to_owned(), object.to_owned()));
        }
    }
    Ok(staged.into_iter().map(|(path, (_, commit))| (path, commit)).collect())
}
