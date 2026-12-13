//! `traced_result`: what a traced run read and which of its programs were not seen, from its report files.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::trace::macos::report_record::ReportRecord;
use crate::trace::macos::resolve_read::resolve_read;
use crate::under_protected_folder::under_protected_folder;
use crate::unseen::Unseen;
use crate::unseen_why::UnseenWhy;

/// From `reports` (each process's pid with its file's records), the paths read and the programs not seen. `parent`
/// is the pid that started the run; `root` the run's own program, `None` when the run never started.
///
/// `read` is every `R` record, resolved. A program is not seen, and named `Protected`, when it is under a protected
/// folder, or when it never loaded the library: the run's own program when no file starts with an `S` whose parent
/// is `parent`; a spawned program when the file of the pid that runs it holds no `S`; an `execve`d one when the next
/// `S`, `F` or `X` in its own file is an `X` or the end of the file (the new image dropped the library, as a hardened
/// program does). An `execve` followed by `F` never ran, so it is not named for missing the library; one to a
/// protected folder is still named. `unseen` holds each program
/// once, in the order found, the run's own program first.
pub(crate) fn traced_result(
    reports: &[(u32, Vec<ReportRecord>)],
    parent: u32,
    root: Option<&Path>,
) -> (BTreeSet<PathBuf>, BTreeMap<PathBuf, crate::ReadKind>, Vec<Unseen>) {
    let mut read = BTreeSet::new();
    let mut kinds: BTreeMap<PathBuf, crate::ReadKind> = BTreeMap::new();
    let mut unseen = Vec::new();
    if let Some(root) = root {
        let started = reports
            .iter()
            .flat_map(|(_, records)| records)
            .any(|record| matches!(record, ReportRecord::Start { ppid, .. } if *ppid == parent));
        if under_protected_folder(root) || !started {
            unseen.push(Unseen { program: root.to_path_buf(), why: UnseenWhy::Protected });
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
                ReportRecord::Exec { pid, program, base } => {
                    let program = resolve_read(base, program);
                    let missed = if *pid == *owner {
                        exec_missed(&records[index + 1..])
                    } else {
                        !reports.iter().any(|(other, records)| other == pid && records.iter().any(|record| matches!(record, ReportRecord::Start { .. })))
                    };
                    let found = Unseen { program, why: UnseenWhy::Protected };
                    if (under_protected_folder(&found.program) || missed) && !unseen.contains(&found) {
                        unseen.push(found);
                    }
                }
                ReportRecord::Start { .. } | ReportRecord::ExecFailed => {}
            }
        }
    }
    (read, kinds, unseen)
}

/// Whether an `execve`'s new image never loaded the library, given the records after its `X` in the same file: the
/// next `S`, `F` or `X` decides; an `S` is the library starting in it, an `F` is an exec that never happened.
fn exec_missed(after: &[ReportRecord]) -> bool {
    !matches!(
        after.iter().find(|record| !matches!(record, ReportRecord::Read { .. })),
        Some(ReportRecord::Start { .. } | ReportRecord::ExecFailed)
    )
}
