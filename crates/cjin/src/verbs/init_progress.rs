//! What `cjin init` is doing, said on standard error as it goes (ruling 70): each stage as it starts, and while one
//! lasts, a line at least every 30 seconds.
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

/// How long a stage goes on before another line says it is still going.
const EVERY: Duration = Duration::from_secs(20);

/// The stage under way, when the last line was said, how many questions Ting has answered, and whether `init` is done.
pub(crate) struct Progress {
    started: Instant,
    state: Mutex<(String, Instant, usize, bool)>,
    wake: Condvar,
}

impl Progress {
    /// Runs `act` with a progress that says a line at least every 30 seconds until `act` returns.
    pub(crate) fn around<R>(act: impl FnOnce(&Progress) -> R) -> R {
        let now = Instant::now();
        let progress = Progress { started: now, state: Mutex::new((String::new(), now, 0, false)), wake: Condvar::new() };
        std::thread::scope(|scope| {
            scope.spawn(|| progress.tick());
            let out = act(&progress);
            progress.state.lock().unwrap_or_else(|e| e.into_inner()).3 = true;
            progress.wake.notify_all();
            out
        })
    }

    /// Says `what` now, as the stage under way.
    pub(crate) fn stage(&self, what: &str) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        state.0 = what.to_string();
        state.1 = Instant::now();
        eprintln!("cjin init: {what}");
    }

    /// One more question answered by Ting.
    pub(crate) fn asked(&self) {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).2 += 1;
    }

    fn tick(&self) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        while !state.3 {
            let wait = EVERY.saturating_sub(state.1.elapsed());
            state = self.wake.wait_timeout(state, wait).unwrap_or_else(|e| e.into_inner()).0;
            if state.3 || state.1.elapsed() < EVERY {
                continue;
            }
            state.1 = Instant::now();
            eprintln!("cjin init: still {} ({} s so far; Ting has answered {} questions)", stage_or_start(&state.0),
                self.started.elapsed().as_secs(), state.2);
        }
    }
}

fn stage_or_start(stage: &str) -> &str {
    if stage.is_empty() { "starting" } else { stage.trim_end_matches('.') }
}
