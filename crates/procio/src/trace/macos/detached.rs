//! Match adopted processes to this trace, even when a protected child wrote no report.
use super::report_record::ReportRecord;
use std::collections::HashMap;
use std::path::Path;
use std::time::SystemTime;

/// A bare pid can belong to a later process. Accept only live children born
/// during this run and no later than the report that identified them.
pub(super) fn detached(
    folder: &Path,
    records: &[(u32, Vec<ReportRecord>)],
    since: SystemTime,
) -> Vec<u32> {
    let mut observed = HashMap::new();
    for (owner, events) in records {
        let Ok(time) = folder.join(owner.to_string()).metadata().and_then(|m| m.modified()) else { continue };
        for event in events {
            let pid = match event {
                ReportRecord::Start { .. } => owner,
                ReportRecord::Exec { pid, .. } | ReportRecord::Tool { pid, .. } => pid,
                _ => continue,
            };
            observed.entry(*pid).and_modify(|t| *t = time.max(*t)).or_insert(time);
        }
    }
    observed.iter().filter_map(|(&pid, &last)| {
        if pid <= 1 || pid == std::process::id() {
            return None;
        }
        let (born, parent) = crate::macos::processes::live(pid)?;
        ((parent == 1 || observed.contains_key(&parent)) && since <= born && born <= last).then_some(pid)
    }).collect()
}
