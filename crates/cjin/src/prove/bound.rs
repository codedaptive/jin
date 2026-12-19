use super::ProveArgs;
use cjin_report::Report;
use std::sync::atomic::AtomicBool;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

pub(super) struct Bound {
    within: Option<Duration>,
    started: Instant,
    pub(super) stopped: fn() -> bool,
    pub(super) said: &'static AtomicBool,
    first: OnceLock<Duration>,
    denied: Mutex<Option<Duration>>,
}

impl Bound {
    pub(super) fn new(within: Option<Duration>, started: Instant) -> Bound {
        Bound {
            within, started, stopped: cjin_runner::stop_requested, said: &crate::STOP_SAID,
            first: OnceLock::new(), denied: Mutex::new(None),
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
        let signalled = (self.stopped)();
        if signalled {
            if let Some(line) = crate::told_to_stop::told_to_stop(self.said, stopped) {
                report.findings.push(line);
            }
            report.exit = crate::stop_exit::stop_exit(report.exit, true);
        }
        if report.exit != 5 {
            return;
        }
        let within = self.within.filter(|_| !signalled);
        let denied = *self.denied.lock().unwrap_or_else(|e| e.into_inner());
        if let (Some(within), Some(_), 0) = (within, denied, launched) {
            report.exit = 4;
            let why = "the bound passed before the first test could be launched";
            report.findings.push(format!(
                "--within {} s left no time to launch a test: {:.1} s had gone on reading, listing and building, and {why}. \
                 Nothing was launched, so the same command could stop at the same place: give a larger --within, or none.",
                within.as_secs(), self.started.elapsed().as_secs_f64()
            ));
            return;
        }
        if let (Some(within), true) = (within, stopped > 0 && report.ran.is_empty()) {
            report.exit = 4;
            report.findings.push(format!(
                "--within {} s: {launched} test runs were started, but the bound stopped {stopped} tests before any test \
                 ended, so nothing was saved and the same command would stop at the same place. Give a larger --within, or none.",
                within.as_secs()
            ));
            return;
        }
        let words: Vec<String> = args.words.iter().map(|w| if w.contains(char::is_whitespace) { format!("{w:?}") } else { w.clone() }).collect();
        report.findings.push(format!("{} tests are left to run; repeat: cjin prove {}", report.remaining, words.join(" ")));
    }
}
