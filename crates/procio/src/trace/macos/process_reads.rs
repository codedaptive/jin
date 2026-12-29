use super::report_record::ReportRecord;
use crate::process_reads::ProcessReads;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

fn mark_unresolved(names: &mut BTreeSet<PathBuf>, path: &Path, unresolved: bool) {
    if unresolved {
        names.insert(path.to_owned());
    }
}

pub(super) fn processes(reports: &[(u32, Vec<ReportRecord>)]) -> BTreeMap<u32, ProcessReads> {
    let mut result = BTreeMap::new();
    for (pid, records) in reports {
        let mut process = ProcessReads { image: last_image(*pid, records), ..Default::default() };
        for record in records {
            match record {
                ReportRecord::Start { ppid, .. } => process.parent = *ppid,
                ReportRecord::Named { thread, path } => {
                    process.named.entry(thread.clone()).or_default().insert(path.clone());
                }
                ReportRecord::Remove { path, unresolved } => {
                    mark_unresolved(&mut process.unresolved_removed, path, *unresolved);
                    process.removed.insert(path.clone());
                }
                ReportRecord::Rename { from, to, unresolved_from, unresolved_to } => {
                    mark_unresolved(&mut process.unresolved_rename_from, from, *unresolved_from);
                    mark_unresolved(&mut process.unresolved_rename_to, to, *unresolved_to);
                    process.renamed.insert(to.clone(), from.clone());
                }
                ReportRecord::Read { path, kind, unresolved } => {
                    mark_unresolved(&mut process.unresolved, path, *unresolved);
                    process.paths.entry(path.clone())
                        .and_modify(|k| *k = (*k).max(*kind)).or_insert(*kind);
                }
                ReportRecord::Exec { program, .. } | ReportRecord::Tool { original: program, .. } => {
                    process.paths.entry(program.clone())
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
            ReportRecord::Exec { pid: target, program } if *target == pid => {
                replaced = Some(std::mem::replace(&mut image, program.clone()));
            }
            ReportRecord::ExecFailed => image = replaced.take().unwrap_or(image),
            _ => {}
        }
    }
    image
}
