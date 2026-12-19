use std::process::Child;
use std::sync::{Mutex, MutexGuard, PoisonError};

pub(crate) struct Watched {
    pub(crate) children: Vec<Child>,
    pub(crate) ended_on_stop: usize,
}

impl Watched {
    pub(crate) fn stop_all(&mut self) -> usize {
        let mut ended = 0;
        for mut child in self.children.drain(..) {
            if matches!(child.try_wait(), Ok(None)) {
                ended += 1;
            }
            cjin_runner::stop_tree(&mut child);
        }
        ended
    }
}

static WATCHED: Mutex<Watched> = Mutex::new(Watched { children: Vec::new(), ended_on_stop: 0 });

pub(crate) fn watched_syncs() -> MutexGuard<'static, Watched> {
    WATCHED.lock().unwrap_or_else(PoisonError::into_inner)
}
