use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::trace::macos::report_record::ReportRecord;
use crate::under_protected_folder::under_protected_folder;
use crate::unseen::Unseen;
use crate::unseen_why::UnseenWhy;

pub(crate) fn traced_result(
    reports: &[(u32, Vec<ReportRecord>)],
    parent: u32,
    root: Option<&Path>,
) -> (BTreeSet<PathBuf>, BTreeMap<PathBuf, crate::ReadKind>, BTreeSet<PathBuf>, Vec<Unseen>) {
    let mut unresolved = BTreeSet::new();
    let mut kinds: BTreeMap<PathBuf, crate::ReadKind> = BTreeMap::new();
    let mut unseen: Vec<_> = root.and_then(|program| unseen_root(reports, parent, program)).into_iter().collect();
    let mut note = |program: PathBuf, why| {
        let found = Unseen { program, why };
        if !unseen.contains(&found) {
            unseen.push(found);
        }
    };
    for (owner, records) in reports {
        for (index, record) in records.iter().enumerate() {
            match record {
                ReportRecord::Read { path, kind, unresolved: failed } => {
                    kinds.entry(path.clone()).and_modify(|k| *k = (*k).max(*kind)).or_insert(*kind);
                    if *failed {
                        unresolved.insert(path.clone());
                    }
                }
                ReportRecord::Protected(program) => note(program.clone(), UnseenWhy::Protected),
                ReportRecord::Exec { pid, .. } | ReportRecord::Tool { pid, .. } => {
                    let later = &records[index + 1..];
                    match launch(reports, *pid, *owner, record, later) {
                        Launch::Probe(path) => {
                            kinds.entry(path).or_insert(crate::ReadKind::Probe);
                        }
                        Launch::Unseen(program, why) => note(program, why),
                        Launch::Seen => {}
                    }
                }
                ReportRecord::Remove { .. } | ReportRecord::Rename { .. } | ReportRecord::Named { .. }
                | ReportRecord::Start { .. } | ReportRecord::NoStart(_) | ReportRecord::ExecFailed => {}
            }
        }
    }
    (kinds.keys().cloned().collect(), kinds, unresolved, unseen)
}

fn unseen_root(reports: &[(u32, Vec<ReportRecord>)], parent: u32, root: &Path) -> Option<Unseen> {
    if under_protected_folder(root) {
        return Some(Unseen { program: root.to_owned(), why: UnseenWhy::Protected });
    }
    let started = reports.iter().flat_map(|(_, records)| records)
        .any(|record| matches!(record, ReportRecord::Start { ppid, .. } if *ppid == parent));
    (!started).then(|| Unseen { program: root.to_owned(), why: UnseenWhy::ReadLost })
}

enum Launch {
    Probe(PathBuf),
    Unseen(PathBuf, UnseenWhy),
    Seen,
}

fn launch(
    reports: &[(u32, Vec<ReportRecord>)], pid: u32, owner: u32, record: &ReportRecord, later: &[ReportRecord],
) -> Launch {
    let missed = if pid == owner {
        match later.iter().find(|r| {
            !matches!(r, ReportRecord::Read { .. } | ReportRecord::Named { .. } | ReportRecord::NoStart(_)
                | ReportRecord::Remove { .. } | ReportRecord::Rename { .. })
        }) {
            Some(ReportRecord::ExecFailed) => return match record {
                ReportRecord::Exec { program, .. } if under_protected_folder(program) => Launch::Probe(program.clone()),
                _ => Launch::Seen,
            },
            Some(ReportRecord::Start { .. }) => false,
            _ => true,
        }
    } else {
        !reports.iter().any(|(other, records)| {
            *other == pid && records.iter().any(|r| matches!(r, ReportRecord::Start { .. }))
        })
    };
    match record {
        ReportRecord::Tool { original, copy, .. } if missed => {
            let reason = copy.as_ref().err().cloned().unwrap_or_else(|| "the signed copy did not load the tracer".into());
            Launch::Unseen(original.clone(), UnseenWhy::TracerCannotStart(Some(reason)))
        }
        ReportRecord::Exec { program, .. } if under_protected_folder(program) => {
            Launch::Unseen(program.clone(), UnseenWhy::Protected)
        }
        ReportRecord::Exec { program, .. } if missed => {
            missing_exec(reports, pid, owner, program, later)
        }
        _ => Launch::Seen,
    }
}

fn missing_exec(
    reports: &[(u32, Vec<ReportRecord>)], pid: u32, owner: u32, program: &Path, later: &[ReportRecord],
) -> Launch {
    if let Some(sandbox) = tool_sandbox(reports, pid, owner) {
        return Launch::Unseen(sandbox, UnseenWhy::Protected);
    }
    let absent = pid != owner && later.contains(&ReportRecord::NoStart(pid))
        && !reports.iter().any(|(other, _)| *other == pid);
    Launch::Unseen(program.to_path_buf(), if absent { UnseenWhy::NotInjected } else { UnseenWhy::ReadLost })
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
