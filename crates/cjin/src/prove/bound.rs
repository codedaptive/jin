use super::ProveArgs;
use cjin_cases::ToolFault;
use cjin_report::Report;
use std::sync::atomic::AtomicBool;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use super::store_not_ready::STORE_NOT_READY;

pub(super) struct Bound {
    within: Option<Duration>,
    pub(super) started: Instant,
    pub(super) first: OnceLock<Duration>,
    denied: Mutex<Option<Duration>>,
    pub(super) stopped: fn() -> bool,
    pub(super) said: &'static AtomicBool,
    pub(super) failed: &'static AtomicBool,
    pub(super) ended: fn() -> u64,
}

impl Bound {
    pub(super) fn new(within: Option<Duration>, started: Instant) -> Bound {
        Bound {
            within, started, first: OnceLock::new(), denied: Mutex::new(None),
            stopped: cjin_runner::stop_requested, said: &crate::STOP_SAID, failed: &crate::SAVE_FAILED,
            ended: cjin_runner::runs_ended,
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

    pub(super) fn close(&self, args: &ProveArgs, launched: usize, stopped: usize, report: &mut Report) {
        if let Some(first) = self.first.get().filter(|_| launched > 0) {
            report.findings.push(format!(
                "the first test was launched {:.1} s after the start; {launched} test runs started in this invocation.",
                first.as_secs_f64()
            ));
        }
        let store = report.findings.iter().position(|said| said.starts_with(STORE_NOT_READY));
        let fault = ToolFault::new("store-not-ready", "The same command once the store is ready; if it stays slow, ccjin prune first");
        let kept = store.is_none_or(|at| {
            crate::save_kept::save_kept(&format!("{}\n{}", report.findings[at], fault.line()), None, self.failed)
        });
        if !kept {
            report.add_fault(fault);
            if report.exit != 1 {
                report.exit = 4;
            }
        }
        if (self.stopped)() || report.findings.iter().any(|line| cjin_runner::ended_by_stop(line)) {
            if let Some(line) = crate::stop_line::stop_line(self.said, usize::try_from((self.ended)()).unwrap_or(usize::MAX), kept) {
                report.findings.insert(store.unwrap_or(report.findings.len()), line);
            }
            report.exit = crate::stop_exit::stop_exit(report.exit, true);
        } else if report.exit == 5 {
            self.check_progress(launched, stopped, report);
        }
        if report.exit == 5 {
            if let Some(line) = super::repeat_line::repeat_line(args, report) {
                report.findings.push(line);
            }
        }
    }

    fn check_progress(&self, launched: usize, stopped: usize, report: &mut Report) {
        let Some(within) = self.within else { return };
        let explanation = if launched == 0 && self.denied.lock().unwrap_or_else(|e| e.into_inner()).is_some() {
            super::no_runs_started::no_runs_started(&format!(
                "--within {} s left no time to launch a test: {:.1} s had gone on reading, listing and building, \
                 so the same command could stop at the same place: give a larger --within, or none.",
                within.as_secs(), self.started.elapsed().as_secs_f64()
            ))
        } else if stopped > 0 && report.ran.is_empty() {
            format!(
                "--within {} s: {launched} test runs were started, but the bound stopped {stopped} tests before any test \
                 ended, so nothing was saved and the same command would stop at the same place. Give a larger --within, or none.",
                within.as_secs()
            )
        } else {
            return;
        };
        report.exit = 4;
        let fault = crate::tool_fault::tool_fault("no-progress", "a longer --within, or none", &explanation);
        report.refusal = Some(fault.trim_start_matches("4:").to_owned());
    }
}
