//! `collect_trace`: the traced run's answer from the reports of the processes the library saw.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::process_report::ProcessReport;
use crate::unseen::Unseen;
use crate::unseen_why::UnseenWhy;

/// The run's reads and the processes not seen, from `reports` (pid and report, one per process the library was
/// loaded into), `job` (pid and program of each process the job saw start, `None` when its program could not be
/// read) and `root` (the run's program's pid and path).
///
/// The reads are every report's reads together. Every process known to the run (the root, one in `job`, or a child
/// or unseen process named in a report) that has no report of its own is one `Unseen` as `NotInjected`, named by the
/// first that has its
/// program: its `job` entry, a report's `child` or `unseen` line, the root's path for the root, else
/// `process <pid>`. One per pid, in pid order: so a root, a child or a process started outside the hooks that the
/// library is not in is named, never silently absent.
pub(crate) fn collect_trace(
    reports: &[(u32, ProcessReport)],
    job: &[(u32, Option<PathBuf>)],
    root: (u32, &Path),
) -> (BTreeSet<PathBuf>, Vec<Unseen>) {
    let read = reports.iter().flat_map(|(_, report)| report.read.iter().cloned()).collect();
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
            program: programs.remove(&pid).unwrap_or_else(|| PathBuf::from(format!("process {pid}"))),
            why: UnseenWhy::NotInjected,
        })
        .collect();
    (read, unseen)
}
