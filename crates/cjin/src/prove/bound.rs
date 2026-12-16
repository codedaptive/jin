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

    /// Whether a launch expected to take `need` (its tests' stored durations; nothing for a file with none) may start:
    /// as `fits` says; always yes with no bound. A yes is a launch: the first one's time is kept.
    pub(super) fn ready(&self, need: Duration) -> bool {
        let ok = self.fits(need);
        if ok {
            self.first.get_or_init(|| self.started.elapsed());
        }
        ok
    }

    /// The same question asked before preparing or building, which launches nothing. Once the bound has passed, no
    /// (ruling 61). Before it, the first launch of the call always fits, so that every call makes progress; a later one
    /// whose stored durations add up to more than the time left is held back (ruling 72).
    pub(super) fn fits(&self, need: Duration) -> bool {
        let Some(within) = self.within else { return true };
        let elapsed = self.started.elapsed();
        let ok = elapsed < within && (self.first.get().is_none() || elapsed + need <= within);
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
        if let (Some(within), Some(_), 0) = (self.within, denied, launched) {
            report.exit = 4;
            let why = "the bound passed before the first test file could be launched";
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
