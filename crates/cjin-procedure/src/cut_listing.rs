use crate::is_ting_wait_line::is_ting_wait_line;
use crate::listing_cut::ListingCut;
use crate::prove::Run;
use crate::select::Selection;
use crate::ting_not_ready::ting_not_ready;
use crate::ting_not_ready_nothing_run::TING_NOT_READY_NOTHING_RUN;
use crate::wide_reason::TING;
use cjin_cases::ToolFault;
use cjin_report::{LateFault, Report};
use cjin_runner::{RunFault, StopKind};
use std::time::Instant;

impl Run<'_> {
    pub(crate) fn cut_listing(
        &mut self, stopped: Option<(String, String, StopKind)>, gone: Option<&String>, classified: Result<(), RunFault>,
        selections: &[(String, String, &Selection)], report: &mut Report,
    ) -> Result<(), RunFault> {
        let met = Instant::now();
        let (stop, late) = match (stopped, classified) {
            (Some((_, text, kind)), classified) => (RunFault::Stopped(kind, text), classified.err()),
            (None, Ok(())) => return Ok(()),
            (None, Err(error)) if ends_listing(&error) => (error, None),
            (None, Err(error)) => {
                self.pend_unclassified(selections, report);
                let Some(gone) = gone else { return Err(error) };
                name_outranked(met, error, report);
                return Err(RunFault::Failed(gone.clone()));
            }
        };
        if let RunFault::Stopped(kind, text) = &stop {
            self.listing_cut.end = Some((*kind, text.strip_prefix(TING).unwrap_or(text).to_owned()));
        }
        self.listing_cut.stops.extend(gone.cloned());
        match late {
            Some(RunFault::Stopped(StopKind::Bound, error)) if is_ting_wait_line(&error) => self.wait_cut = Some(error),
            Some(error) => sort(met, error, &mut self.listing_cut),
            None => {}
        }
        if let Err((met, error)) = self.pend_listed(selections, report) {
            sort(met, error, &mut self.listing_cut);
        }
        self.pend_unclassified(selections, report);
        Err(self.listing_cut.stops.first().cloned().map_or(stop, RunFault::Failed))
    }
}

fn ends_listing(error: &RunFault) -> bool {
    matches!(error, RunFault::Stopped(..))
}

fn name_outranked(met: Instant, error: RunFault, report: &mut Report) {
    let mut sorted = ListingCut::default();
    sort(met, error, &mut sorted);
    for late in sorted.late {
        report.add_late_fault(late);
    }
    let stops = sorted.stops.iter().map(|stop| stop.strip_prefix("1:").unwrap_or(stop).to_owned());
    for line in sorted.causes.into_iter().chain(stops) {
        if !report.findings.contains(&line) {
            report.findings.push(line);
        }
    }
}

fn sort(met: Instant, error: RunFault, cut: &mut ListingCut) {
    let error = match error {
        RunFault::Stopped(kind, text) => {
            let bound = kind == StopKind::Bound;
            if cut.later_end.is_none() && cut.end.as_ref().is_none_or(|(first, _)| (*first == StopKind::Bound) != bound) {
                cut.later_end = Some((kind, text.strip_prefix(TING).unwrap_or(&text).to_owned()));
            }
            return;
        }
        RunFault::Failed(text) => text,
    };
    if error.starts_with("1:") {
        cut.stops.push(error);
        return;
    }
    let text = error.strip_prefix(TING).unwrap_or(&error);
    let (fault, cause) = match ToolFault::from_text(text) {
        Some(fault) => (fault, ToolFault::cause(text)),
        None if error.starts_with(TING) => (ting_not_ready(), Some(format!("{TING_NOT_READY_NOTHING_RUN}: {text}"))),
        None => (ToolFault::internal(), Some(text.strip_prefix("4:").unwrap_or(text).to_owned())),
    };
    cut.causes.extend(cause);
    cut.late.push(LateFault { fault, met });
}

#[cfg(test)]
#[path = "cut_listing_tests.rs"]
mod tests;
