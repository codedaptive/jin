use cjin_cases::{ToolFault, NO_PROGRESS};
use cjin_report::{Report, StopKind};
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub(super) struct Bound {
    pub(super) within: Option<Duration>,
    pub(super) started: Instant,
    pub(super) denied: Mutex<Option<Duration>>,
    pub(super) stopped: fn() -> bool,
    pub(super) stop_requested_at: fn() -> Option<Instant>,
    pub(super) said: &'static AtomicBool,
}

impl Bound {
    pub(super) fn new(within: Option<Duration>, started: Instant) -> Bound {
        Bound {
            within, started, denied: Mutex::new(None),
            stopped: cjin_runner::stop_requested, stop_requested_at: cjin_runner::stop_requested_at,
            said: &crate::STOP_SAID,
        }
    }

    pub(super) fn ready(&self, need: Duration) -> bool {
        if (self.stopped)() {
            return false;
        }
        let Some(within) = self.within else { return true };
        let elapsed = self.started.elapsed();
        elapsed < within && elapsed + need <= within
    }

    pub(super) fn close(&self, first: Option<Instant>, launched: usize, stopped: usize, listings_saved: usize, report: &mut Report) {
        let at = report.findings.len();
        if !self.told(stopped, report) && report.exit == 5 {
            self.check_progress(launched, stopped, listings_saved, report);
        }
        let counted = report.faults.iter().any(|fault| fault.reason == NO_PROGRESS);
        self.said_first(first, at, launched, counted, report);
    }

    fn check_progress(&self, launched: usize, stopped: usize, listings_saved: usize, report: &mut Report) {
        let saved = super::saved_progress::saved_progress(report, listings_saved);
        let Some(within) = self.within.filter(|_| !saved) else { return };
        let Some(explanation) = self.explanation(within, launched, stopped, report) else { return };
        report.exit = 4;
        report.refusal = Some(explanation);
        report.add_fault(ToolFault::new(NO_PROGRESS, "a longer --within, or none"));
    }

    fn explanation(&self, within: Duration, launched: usize, stopped: usize, report: &Report) -> Option<String> {
        let denied = self.denied.lock().unwrap_or_else(|e| e.into_inner()).is_some();
        let unended = report.ran.iter().all(|ran| ran.outcome == "skipped")
            .then(|| self.unended(within, launched, stopped, denied)).flatten();
        unended.or_else(|| {
            let cut = denied || (report.stop_kind.contains(&StopKind::Bound) && report.bound_left_work());
            cut.then(|| {
                format!(
                    "--within {} s: {}, but no test result or listing was saved, so the same command would stop at the same place. \
                     Give a larger --within, or none.",
                    within.as_secs(), started(launched)
                )
            })
        })
    }

    fn unended(&self, within: Duration, launched: usize, stopped: usize, denied: bool) -> Option<String> {
        let explanation = if launched == 0 && self.started.elapsed() >= within {
            format!(
                "--within {} s: 0 test runs started; {:.1} s had gone before any test could start and no time was left to start one, \
                 so nothing was saved and the same command would stop at the same place. Give a larger --within, or none.",
                within.as_secs(), self.started.elapsed().as_secs_f64()
            )
        } else if stopped > 0 {
            format!(
                "--within {} s: {launched} test runs were started, but the bound stopped {stopped} tests before any test \
                 ended, so nothing was saved and the same command would stop at the same place. Give a larger --within, or none.",
                within.as_secs()
            )
        } else if denied {
            format!(
                "--within {} s: {}, but none ended with a result before the bound held back the next run, \
                 so no test result was saved and the same command would stop at the same place. Give a larger --within, or none.",
                within.as_secs(), started(launched)
            )
        } else {
            return None;
        };
        Some(explanation)
    }
}

fn started(launched: usize) -> String {
    let runs = if launched == 1 { "run was" } else { "runs were" };
    format!("{launched} test {runs} started")
}
