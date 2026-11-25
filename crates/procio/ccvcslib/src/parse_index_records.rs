//! `parse_index_records`: the records of `git ls-files -s -z` output.

use super::index_record::IndexRecord;
use super::VcsError;

/// Each NUL-separated `<mode> SP <object> SP <stage> TAB <path>` record of `stdout`, in git's order, empty records
/// dropped (so a last record without its NUL still counts). The path is everything after the first TAB, so a path
/// holding spaces or tabs is kept whole. Failed, naming the record, for a record with no TAB, a header that is not
/// three non-empty space-separated UTF-8 fields, or an empty path: an answer that cannot be read whole is not given
/// in part. Reads the index listings of `parse_nested_pins` and `git_track_paths_with_kinds`.
pub(crate) fn parse_index_records(stdout: &[u8]) -> Result<Vec<IndexRecord>, VcsError> {
    stdout.split(|byte| *byte == 0).filter(|record| !record.is_empty()).map(read_record).collect()
}

/// One record, or Failed with the record and what is wrong with it.
fn read_record(record: &[u8]) -> Result<IndexRecord, VcsError> {
    let failed = |why: &str| VcsError::Failed(format!("the index record {} {why}", String::from_utf8_lossy(record)).into());
    let at = record.iter().position(|byte| *byte == b'\t').ok_or_else(|| failed("has no tab"))?;
    let (header, path) = (&record[..at], &record[at + 1..]);
    let fields: Vec<&str> = std::str::from_utf8(header).map(|header| header.split(' ').collect()).unwrap_or_default();
    let [mode, object, stage] = fields[..] else {
        return Err(failed("does not have a mode, object and stage"));
    };
    if mode.is_empty() || object.is_empty() || stage.is_empty() {
        return Err(failed("does not have a mode, object and stage"));
    }
    if path.is_empty() {
        return Err(failed("has an empty path"));
    }
    Ok(IndexRecord { mode: mode.to_owned(), object: object.to_owned(), stage: stage.to_owned(), path: path.to_vec() })
}
