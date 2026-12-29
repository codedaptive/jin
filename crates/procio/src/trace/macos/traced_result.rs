//! `traced_result`: what a traced run read and which of its programs were not seen, from its report files.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::trace::macos::report_record::ReportRecord;
use crate::trace::macos::resolve_read::resolve_read;
use crate::under_protected_folder::under_protected_folder;
use crate::unseen::Unseen;
use crate::unseen_why::UnseenWhy;

pub(crate) fn traced_result(
    reports: &[(u32, Vec<ReportRecord>)],
    parent: u32,
    root: Option<&Path>,
) -> (BTreeSet<PathBuf>, BTreeMap<PathBuf, crate::ReadKind>, Vec<Unseen>) {
    let mut read = BTreeSet::new();
    let mut kinds: BTreeMap<PathBuf, crate::ReadKind> = BTreeMap::new();
    let mut unseen = Vec::new();
    let mut note = |program: PathBuf, why| {
        let found = Unseen { program, why };
        if !unseen.contains(&found) {
            unseen.push(found);
        }
    };
    if let Some(root) = root {
        let started = reports
            .iter()
            .flat_map(|(_, records)| records)
            .any(|record| matches!(record, ReportRecord::Start { ppid, .. } if *ppid == parent));
        if under_protected_folder(root) {
            note(root.to_path_buf(), UnseenWhy::Protected);
        } else if !started {
            note(root.to_path_buf(), UnseenWhy::ReadLost);
        }
    }
    for (owner, records) in reports {
        for (index, record) in records.iter().enumerate() {
            match record {
                ReportRecord::Read { base, path, kind } => {
                    let resolved = resolve_read(base, path);
                    let strongest = kinds.get(&resolved).map_or(*kind, |k| (*k).max(*kind));
                    kinds.insert(resolved.clone(), strongest);
                    read.insert(resolved);
                }
                ReportRecord::Protected(program) => note(program.clone(), UnseenWhy::Protected),
                ReportRecord::Exec { pid, .. } | ReportRecord::Tool { pid, .. } => {
                    let missed = if *pid == *owner {
                        match records[index + 1..].iter().find(|r| {
                            !matches!(r, ReportRecord::Read { .. } | ReportRecord::Named { .. } | ReportRecord::NoStart(_))
                        }) {
                            Some(ReportRecord::ExecFailed) => {
                                if let ReportRecord::Exec { program, base, .. } = record {
                                    let path = resolve_read(base, program);
                                    if under_protected_folder(&path) {
                                        kinds.entry(path.clone()).or_insert(crate::ReadKind::Probe);
                                        read.insert(path);
                                    }
                                }
                                continue;
                            }
                            Some(ReportRecord::Start { .. }) => false,
                            _ => true,
                        }
                    } else {
                        !reports.iter().any(|(other, records)| other == pid && records.iter().any(|record| matches!(record, ReportRecord::Start { .. })))
                    };
                    if let ReportRecord::Tool { original, copy, .. } = record {
                        if missed {
                            let reason = copy.as_ref().err().cloned()
                                .unwrap_or_else(|| "the signed copy did not load the tracer".into());
                            note(original.clone(), UnseenWhy::TracerCannotStart(Some(reason)));
                        }
                        continue;
                    }
                    let ReportRecord::Exec { program, base, .. } = record else { continue };
                    let program = resolve_read(base, program);
                    if under_protected_folder(&program) {
                        note(program, UnseenWhy::Protected);
                    } else if let Some(sandbox) = tool_sandbox(reports, *pid, *owner).filter(|_| missed) {
                        note(sandbox, UnseenWhy::Protected);
                    } else if missed {
                        let absent = pid != owner && records[index + 1..].contains(&ReportRecord::NoStart(*pid))
                            && !reports.iter().any(|(other, _)| other == pid);
                        note(program, if absent { UnseenWhy::NotInjected } else { UnseenWhy::ReadLost });
                    }
                }
                ReportRecord::Named { .. } | ReportRecord::Start { .. } | ReportRecord::NoStart(_) | ReportRecord::ExecFailed => {}
            }
        }
    }
    (read, kinds, unseen)
}

const TOOL_SANDBOXES: [&str; 1] = ["/usr/bin/sandbox-exec"];

fn tool_sandbox(reports: &[(u32, Vec<ReportRecord>)], pid: u32, owner: u32) -> Option<PathBuf> {
    if pid != owner {
        return None;
    }
    reports.iter().flat_map(|(_, records)| records).find_map(|record| match record {
        ReportRecord::Tool { pid, original, .. } if *pid == owner && TOOL_SANDBOXES.iter().any(|s| original == Path::new(s)) => {
            Some(original.clone())
        }
        _ => None,
    })
}
