use crate::WaitEnd;
use std::process::{Child, ExitStatus};
use std::time::{Duration, Instant};

trait Waitable {
    fn try_wait(&mut self) -> std::io::Result<Option<ExitStatus>>;
    fn look(&mut self);
    fn stop_tree(&mut self);
    fn grace(&mut self) {}
}

struct Watched<'a> {
    child: &'a mut Child,
    family: crate::Family,
}

impl Waitable for Watched<'_> {
    fn try_wait(&mut self) -> std::io::Result<Option<ExitStatus>> {
        self.child.try_wait()
    }

    fn look(&mut self) {
        self.family.look(self.child.id());
    }

    fn stop_tree(&mut self) {
        #[cfg(unix)]
        self.family.end(self.child.id());
        crate::stop_tree(self.child);
    }

    fn grace(&mut self) {
        #[cfg(unix)]
        crate::give_grace::give_grace(self.child, &mut self.family);
    }
}

fn wait_on(
    child: &mut impl Waitable,
    until: Option<Instant>,
    stopped: impl Fn() -> bool,
) -> Result<WaitEnd, String> {
    let mut next_look = Instant::now();
    loop {
        if stopped() {
            child.grace();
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
    let mut watched = Watched {
        child,
        family: crate::Family::default(),
    };
    wait_on(&mut watched, until, crate::stop_requested)
}

#[cfg(test)]
#[path = "wait_stoppable_tests.rs"]
mod tests;
