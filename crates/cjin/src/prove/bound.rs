use super::ProveArgs;
use cjin_cases::NO_PROGRESS;
use cjin_report::Report;
use std::sync::atomic::AtomicBool;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

pub(super) struct Bound {
    within: Option<Duration>,
    pub(super) started: Instant,
    pub(super) first: OnceLock<Duration>,
    denied: Mutex<Option<Duration>>,
    pub(super) stopped: fn() -> bool,
    pub(super) said: &'static AtomicBool,
}

impl Bound {
    pub(super) fn new(within: Option<Duration>, started: Instant) -> Bound {
        Bound {
            within, started, first: OnceLock::new(), denied: Mutex::new(None),
            stopped: cjin_runner::stop_requested, said: &crate::STOP_SAID,
        }
    }

    pub(super) fn ready(&self, need: Duration) -> bool {
        let ok = self.fits(need);
        if ok {
            self.first.get_or_init(|| self.started.elapsed());
        }
        ok
    }

    pub(super) fn fits(&self, need: Duration) -> bool {
        if (self.stopped)() {
            return false;
        }
        let Some(within) = self.within else { return true };
        let elapsed = self.started.elapsed();
        let ok = elapsed < within && (self.first.get().is_none() || elapsed + need <= within);
        if !ok {
            self.denied.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert(need);
        }
        ok
    }

    pub(super) fn close(&self, args: &ProveArgs, launched: usize, stopped: usize, listings_saved: usize, report: &mut Report) {
        let at = report.findings.len();
        let refused = !self.told(stopped, report)
            && report.exit == 5
            && self.check_progress(launched, stopped, listings_saved, report);
        if let Some(first) = self.first.get().filter(|_| launched > 0) {
            let counted = refused || report.faults.iter().any(|fault| fault.reason == NO_PROGRESS);
            report.findings.insert(at, first_launch(*first, launched, counted));
        }
        if report.exit == 5 {
            if let Some(line) = super::repeat_line::repeat_line(args, report) {
                report.findings.push(line);
            }
        }
    }

    fn check_progress(&self, launched: usize, stopped: usize, listings_saved: usize, report: &mut Report) -> bool {
        let Some(within) = self.within.filter(|_| listings_saved == 0) else { return false };
        let denied = self.denied.lock().unwrap_or_else(|e| e.into_inner()).is_some();
        let explanation = if launched == 0 && denied {
            format!(
                "--within {} s left no time to launch a test: {:.1} s had gone on reading, listing and building, and the bound passed before the first test could be launched. \
                 Nothing was launched, so the same command could stop at the same place: give a larger --within, or none.",
                within.as_secs(), self.started.elapsed().as_secs_f64()
            )
        } else if stopped > 0 && report.ran.is_empty() {
            format!(
                "--within {} s: {launched} test runs were started, but the bound stopped {stopped} tests before any test \
                 ended, so nothing was saved and the same command would stop at the same place. Give a larger --within, or none.",
                within.as_secs()
            )
        } else if denied && report.ran.is_empty() {
            let runs = if launched == 1 { "run was" } else { "runs were" };
            format!(
                "--within {} s: {launched} test {runs} started, but none ended with a result before the bound held back the next run, \
                 so no test result was saved and the same command would stop at the same place. Give a larger --within, or none.",
                within.as_secs()
            )
        } else {
            return false;
        };
        report.exit = 4;
        let fault = crate::tool_fault::tool_fault(NO_PROGRESS, "a longer --within, or none", &explanation);
        report.refusal = Some(fault.trim_start_matches("4:").to_owned());
        true
    }
}

fn first_launch(first: Duration, launched: usize, counted: bool) -> String {
    let count = if counted { String::new() } else { format!("; {launched} test runs started in this invocation") };
    format!("the first test was launched {:.1} s after the start{count}.", first.as_secs_f64())
}
