use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::process_report::ProcessReport;
use crate::unseen::Unseen;
use crate::unseen_why::UnseenWhy;

type Paths = BTreeSet<PathBuf>;
type Collected = (Paths, Paths, Vec<Unseen>, Paths, BTreeMap<PathBuf, PathBuf>, Paths, Paths, Paths);

pub(crate) fn collect_trace(
    reports: &[(u32, ProcessReport)],
    job: &[(u32, Option<PathBuf>)],
    root: (u32, &Path),
) -> Collected {
    let read = reports.iter().flat_map(|(_, report)| report.read.keys().cloned()).collect();
    let union = |paths: fn(&ProcessReport) -> &Paths| -> Paths {
        reports.iter().flat_map(|(_, report)| paths(report).iter().cloned()).collect()
    };
    let started = || reports.iter().flat_map(|(_, report)| report.children.iter().chain(&report.unseen));
    let mut programs: BTreeMap<u32, PathBuf> = BTreeMap::new();
    for (pid, image) in job {
        if let Some(image) = image {
            programs.entry(*pid).or_insert_with(|| image.clone());
        }
    }
    for (pid, image) in started() {
        programs.entry(*pid).or_insert_with(|| image.clone());
    }
    programs.entry(root.0).or_insert_with(|| root.1.to_path_buf());
    let known: BTreeSet<u32> =
        job.iter().map(|(pid, _)| *pid).chain(started().map(|(pid, _)| *pid)).chain([root.0]).collect();
    let unseen = known
        .into_iter()
        .filter(|pid| !reports.iter().any(|(seen, _)| seen == pid))
        .map(|pid| Unseen {
            program: programs.get(&pid).cloned().unwrap_or_else(|| PathBuf::from(format!("process {pid}"))),
            why: UnseenWhy::NotInjected,
        })
        .chain(reports.iter().filter_map(|(pid, report)| {
            Some(Unseen {
                why: report.read_loss.clone()?,
                program: report.image.clone().or_else(|| programs.get(pid).cloned())
                    .unwrap_or_else(|| PathBuf::from(format!("process {pid}"))),
            })
        }))
        .collect();
    let renamed = reports.iter().flat_map(|(_, report)| &report.renamed)
        .map(|(to, from)| (to.clone(), from.clone())).collect();
    (
        read,
        union(|p| &p.unresolved),
        unseen,
        union(|p| &p.removed),
        renamed,
        union(|p| &p.unresolved_removed),
        union(|p| &p.unresolved_rename_from),
        union(|p| &p.unresolved_rename_to),
    )
}
