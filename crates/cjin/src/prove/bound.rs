//! The caller's bound on one `prove` (rulings 49 and 61): `--within`, counted from the start of the invocation.
use super::ProveArgs;
use cjin_report::Report;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// The bound, if any, the start of the invocation, when the first test file was launched, and the time the first
/// launch `ready` turned down needed.
pub(super) struct Bound {
    within: Option<Duration>,
    started: Instant,
    first: OnceLock<Duration>,
    denied: Mutex<Option<Duration>>,
}

impl Bound {
    pub(super) fn new(within: Option<Duration>, started: Instant) -> Bound {
        Bound { within, started, first: OnceLock::new(), denied: Mutex::new(None) }
    }

    /// Whether a launch expected to take `need` (its tests' stored durations; nothing for a file with none) fits in what
    /// is left of the bound, counted from the start of the process; always yes with none. After the bound has passed
    /// nothing is launched (ruling 61). A yes is a launch: the first one's time is kept.
    pub(super) fn ready(&self, need: Duration) -> bool {
        let ok = self.fits(need);
        if ok {
            self.first.get_or_init(|| self.started.elapsed());
        }
        ok
    }

    /// The same question asked before preparing or building, which launches nothing.
    pub(super) fn fits(&self, need: Duration) -> bool {
        let ok = self.within.is_none_or(|within| self.started.elapsed() + need <= within);
        if !ok {
            self.denied.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert(need);
        }
        ok
    }

    /// Says when the first test file was launched and how many file runs started. With tests left to run (exit 5):
    /// when nothing could be launched within the bound, says why and exits 4 instead of asking to be repeated;
    /// otherwise names the same command to repeat. A failure or a refusal has already outranked 5.
    pub(super) fn close(&self, args: &ProveArgs, launched: usize, report: &mut Report) {
        if let Some(first) = self.first.get().filter(|_| launched > 0) {
            report.findings.push(format!(
                "the first test file was launched {:.1} s after the start; {launched} file runs started in this invocation.",
                first.as_secs_f64()
            ));
        }
        if report.exit != 5 {
            return;
        }
        let denied = *self.denied.lock().unwrap_or_else(|e| e.into_inner());
        if let (Some(within), Some(need), 0) = (self.within, denied, launched) {
            report.exit = 4;
            let why = if need.is_zero() {
                "the bound passed before the first test file could be launched".to_string()
            } else {
                format!("the first test file's stored durations say it takes {:.1} s, more than was left", need.as_secs_f64())
            };
            report.findings.push(format!(
                "--within {} s left no time to launch a test: {:.1} s had gone on reading, listing and building, and {why}. \
                 Nothing was launched, so the same command could stop at the same place: give a larger --within, or none.",
                within.as_secs(), self.started.elapsed().as_secs_f64()
            ));
            return;
        }
        let words: Vec<String> = args.words.iter().map(|w| if w.contains(char::is_whitespace) { format!("{w:?}") } else { w.clone() }).collect();
        report.findings.push(format!("{} tests are left to run; repeat: cjin prove {}", report.remaining, words.join(" ")));
    }
}
