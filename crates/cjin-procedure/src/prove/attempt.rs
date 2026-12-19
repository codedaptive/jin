use super::open::open;
use crate::wide_reason::TING;
use crate::{Ask, Proved, World};
use cjin_discovery::MissingStore;
use cjin_report::Report;

pub(super) fn attempt(world: &World, missing: &MissingStore, ask: &Ask, wide: Option<String>, report: &mut Report) -> Result<Proved, (String, usize)> {
    let mut run = None;
    let walked = open(world, missing, ask, wide, report).and_then(|r| run.insert(r).walk(report));
    report.remaining = report.pending.len();
    report.inventory = report.answered.len() + report.held + report.ran.len() + report.pending.len();
    report.total_unknown |= walked.as_ref().is_err_and(|error| !error.starts_with(TING))
        || run.as_ref().is_some_and(|r| !r.failed.is_empty() || !r.bounded.is_empty() || !r.unlisted.is_empty());
    let mut proved = run.map(|r| r.proved).unwrap_or_default();
    let stopped = crate::stop_finding::stop_finding(walked, report);
    if report.exit != 1 {
        report.exit = cjin_report::finish::exit_code(report);
    }
    proved.stopped += stopped.map_err(|error| (error, proved.launched))?;
    Ok(proved)
}
