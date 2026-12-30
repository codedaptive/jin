use crate::failed_fault::failed_fault;
use crate::prove::Run;
use crate::selection::Selection;
use crate::TableWatch;
use cjin_cases::cannot_watch_fault;
use cjin_report::Report;
use cjin_runner::{RunFault, StopKind};
use read_regular::{shape, PathShape};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

impl Run<'_> {
    pub(crate) fn start_table_watch(
        &mut self, walked: [&BTreeMap<String, BTreeSet<String>>; 2], selections: &[(String, String, &Selection)], report: &mut Report,
    ) -> Result<(), RunFault> {
        let Some((watch, started)) = self.table else { return Ok(()) };
        let listing_roots: BTreeSet<&String> = walked.iter().flat_map(|roots| roots.values().flatten()).collect();
        let listing_roots: Vec<String> = listing_roots.into_iter().cloned().collect();
        let cut = watch_once(
            watch, &listable, started, &listing_roots, &mut self.work.start_refused, &cjin_runner::launch_refused, report,
        )?;
        let Some(kind) = cut else { return Ok(()) };
        let stopped = (String::new(), cjin_runner::stop_text(kind, "the look before the watch"), kind);
        self.cut_listing(Some(stopped), None, Ok(()), selections, report)
    }
}

fn listable(root: &Path) -> bool {
    shape(root) == PathShape::Directory && std::fs::read_dir(root).is_ok()
}

fn watch_once(
    watch: TableWatch, can_list: &dyn Fn(&Path) -> bool, started: &OnceLock<Vec<PathBuf>>, listing_roots: &[String],
    refused: &mut Option<String>, permit: &dyn Fn() -> Option<StopKind>, report: &mut Report,
) -> Result<Option<StopKind>, RunFault> {
    if started.get().is_some() {
        return Ok(None);
    }
    let error = match refused {
        Some(error) => error.clone(),
        None => {
            let supplied = watch.roots.watch_roots(listing_roots, &|| permit().is_none());
            let watched: Vec<PathBuf> =
                supplied.into_iter().take_while(|_| permit().is_none()).filter(|root| can_list(root)).collect();
            if let Some(kind) = permit() {
                return Ok(Some(kind));
            }
            match watch.judge.start(&watched) {
                Ok(()) => {
                    let _ = started.set(watched);
                    return Ok(None);
                }
                Err(refusal) => refused.insert(cannot_watch_fault(&refusal)).clone(),
            }
        }
    };
    report.exit = 4;
    report.add_fault(failed_fault(&error).0);
    Err(RunFault::Failed(error))
}

#[cfg(test)]
#[path = "start_table_watch_tests.rs"]
mod tests;
