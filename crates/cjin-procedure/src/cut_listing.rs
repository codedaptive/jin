use crate::is_ting_wait_line::is_ting_wait_line;
use crate::listing_cut::ListingCut;
use crate::prove::Run;
use crate::select::Selection;
use crate::stop_of::stop_of;
use crate::ting_not_ready::ting_not_ready;
use crate::ting_not_ready_nothing_run::TING_NOT_READY_NOTHING_RUN;
use crate::wide_reason::TING;
use cjin_cases::ToolFault;
use cjin_report::{LateFault, Report};
use std::time::Instant;

impl Run<'_> {
    pub(crate) fn cut_listing(
        &mut self, stopped: Option<(String, String)>, gone: Option<&String>, classified: Result<(), String>,
        selections: &[(String, String, &Selection)], report: &mut Report,
    ) -> Result<(), String> {
        let met = Instant::now();
        let (stop, late) = match (stopped, classified) {
            (Some((_, stop)), classified) => (stop, classified.err()),
            (None, Ok(())) => return Ok(()),
            (None, Err(error)) if ends_listing(&error) => (error.strip_prefix(TING).unwrap_or(&error).to_owned(), None),
            (None, Err(error)) => {
                self.pend_unclassified(selections, report);
                let Some(gone) = gone else { return Err(error) };
                name_outranked(met, error, report);
                return Err(gone.clone());
            }
        };
        self.listing_cut.end = Some(stop.clone());
        self.listing_cut.stops.extend(gone.cloned());
        match late {
            Some(error) if is_ting_wait_line(&error) => self.wait_cut = Some(error),
            Some(error) => sort(met, error, &mut self.listing_cut),
            None => {}
        }
        if let Err((met, error)) = self.pend_listed(selections, report) {
            sort(met, error, &mut self.listing_cut);
        }
        self.pend_unclassified(selections, report);
        Err(self.listing_cut.stops.first().cloned().unwrap_or(stop))
    }
}

fn ends_listing(error: &str) -> bool {
    stop_of(error).is_some() && ToolFault::from_text(error).is_none()
}

fn name_outranked(met: Instant, error: String, report: &mut Report) {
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

fn sort(met: Instant, error: String, cut: &mut ListingCut) {
    if error.starts_with("1:") {
        cut.stops.push(error);
        return;
    }
    let text = error.strip_prefix(TING).unwrap_or(&error);
    let (fault, cause) = match (ToolFault::from_text(text), stop_of(text)) {
        (Some(fault), _) => (fault, ToolFault::cause(text)),
        (None, Some(kind)) => {
            if cut.later_end.is_none() && cut.end.as_deref().and_then(stop_of) != Some(kind) {
                cut.later_end = Some(text.to_owned());
            }
            return;
        }
        (None, None) if error.starts_with(TING) => (ting_not_ready(), Some(format!("{TING_NOT_READY_NOTHING_RUN}: {text}"))),
        (None, None) => (ToolFault::internal(), Some(text.strip_prefix("4:").unwrap_or(text).to_owned())),
    };
    cut.causes.extend(cause);
    cut.late.push(LateFault { fault, met });
}

#[cfg(test)]
#[path = "cut_listing_tests.rs"]
mod tests;
