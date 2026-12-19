use crate::WaitEnd;
use std::process::{Child, ExitStatus};
use std::time::{Duration, Instant};

pub(crate) trait Waitable {
    fn try_wait(&mut self) -> std::io::Result<Option<ExitStatus>>;
    fn look(&mut self);
    fn stop_tree(&mut self);
}

pub(crate) struct Watched<'a> {
    pub(crate) child: &'a mut Child,
    pub(crate) family: &'a mut crate::Family,
}

impl Waitable for Watched<'_> {
    fn try_wait(&mut self) -> std::io::Result<Option<ExitStatus>> {
        self.child.try_wait()
    }

    fn look(&mut self) {
        self.family.look(self.child.id());
    }

    fn stop_tree(&mut self) {
        self.family.stop(self.child);
    }
}

pub(crate) fn wait_on(
    child: &mut impl Waitable,
    until: Option<Instant>,
    stopped: impl Fn() -> bool,
) -> Result<WaitEnd, String> {
    let mut next_look = Instant::now();
    loop {
        if stopped() {
            child.stop_tree();
            return Ok(WaitEnd::Stopped);
        }
        match child.try_wait() {
            Ok(Some(status)) => return Ok(WaitEnd::Exited(status)),
            Err(error) => {
                child.stop_tree();
                return Err(error.to_string());
            }
            Ok(None) => {}
        }
        if until.is_some_and(|end| Instant::now() >= end) {
            child.stop_tree();
            return Ok(WaitEnd::Deadline);
        }
        if Instant::now() >= next_look {
            child.look();
            next_look = Instant::now() + Duration::from_millis(250);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

pub fn wait_stoppable(child: &mut Child, until: Option<Instant>) -> Result<WaitEnd, String> {
    crate::Family::default().wait(child, until)
}

#[cfg(test)]
#[path = "wait_stoppable_tests.rs"]
mod tests;
