use super::{report_record::ReportRecord, resolve_read::resolve_read};
use crate::traced_run::ProcessReads;
use std::collections::BTreeMap;
use std::path::PathBuf;

pub(super) fn processes(reports: &[(u32, Vec<ReportRecord>)]) -> BTreeMap<u32, ProcessReads> {
    let mut result = BTreeMap::new();
    for (pid, records) in reports {
        let mut process = ProcessReads { image: last_image(*pid, records), ..Default::default() };
        for record in records {
            match record {
                ReportRecord::Start { ppid, .. } => process.parent = *ppid,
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

fn last_image(pid: u32, records: &[ReportRecord]) -> PathBuf {
    let mut image = PathBuf::new();
    let mut replaced = None;
    for record in records {
        match record {
            ReportRecord::Start { exe, .. } => {
                image = exe.clone();
                replaced = None;
            }
            ReportRecord::Exec { pid: target, program, base } if *target == pid => {
                replaced = Some(std::mem::replace(&mut image, resolve_read(base, program)));
            }
            ReportRecord::ExecFailed => image = replaced.take().unwrap_or(image),
            _ => {}
        }
    }
    image
}
