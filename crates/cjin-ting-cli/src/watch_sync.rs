use crate::{CliTing, PAUSE};
use std::process::Child;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

impl CliTing {
    pub(crate) fn watch_sync(&self, child: Child, family: cjin_runner::Family, until: Option<Instant>) {
        let call_end = Arc::clone(&self.call_end);
        let mut watchers = self.watchers.lock().unwrap_or_else(|e| e.into_inner());
        watchers.retain(|handle| !handle.is_finished());
        watchers.push(std::thread::spawn(move || watch(child, family, until, &call_end)));
    }
}

fn watch(mut child: Child, mut family: cjin_runner::Family, until: Option<Instant>, call_end: &Mutex<Option<Instant>>) {
    let mut next_look = Instant::now();
    loop {
        let shared = *call_end.lock().unwrap_or_else(|e| e.into_inner());
        let bound = [until, shared].into_iter().flatten().min();
        if !matches!(child.try_wait(), Ok(None)) || cjin_runner::stop_requested() || bound.is_some_and(|end| Instant::now() >= end) {
            let _ = family.wait(&mut child, bound);
            return;
        }
        if Instant::now() >= next_look {
            family.look(child.id());
            next_look = Instant::now() + PAUSE;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}
