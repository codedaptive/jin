use super::{report_record::ReportRecord, resolve_read::resolve_read};
use crate::traced_run::ProcessReads;
use std::collections::BTreeMap;

pub(super) fn processes(reports: &[(u32, Vec<ReportRecord>)]) -> BTreeMap<u32, ProcessReads> {
    let mut result = BTreeMap::new();
    for (pid, records) in reports {
        let mut process = ProcessReads::default();
        for record in records {
            match record {
                ReportRecord::Start { exe, ppid } => {
                    process.parent = *ppid;
                    process.image = exe.clone();
                }
                ReportRecord::Named { thread, base, path } => {
                    process.named.entry(thread.clone()).or_default().insert(resolve_read(base, path));
                }
                ReportRecord::Read { base, path, kind } => {
                    process.paths.entry(resolve_read(base, path))
                        .and_modify(|k| *k = (*k).max(*kind)).or_insert(*kind);
                }
                ReportRecord::Exec { program, base, .. } => {
                    process.paths.entry(resolve_read(base, program))
                        .and_modify(|k| *k = (*k).max(crate::ReadKind::Open)).or_insert(crate::ReadKind::Open);
                }
                ReportRecord::Tool { original, .. } => {
                    process.paths.entry(original.clone())
                        .and_modify(|k| *k = (*k).max(crate::ReadKind::Open)).or_insert(crate::ReadKind::Open);
                }
                _ => {}
            }
        }
        result.insert(*pid, process);
    }
    result
}
