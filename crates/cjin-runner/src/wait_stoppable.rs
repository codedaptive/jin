use crate::WaitEnd;
use std::process::{Child, ExitStatus};
use std::time::{Duration, Instant};

trait Waitable {
    fn try_wait(&mut self) -> std::io::Result<Option<ExitStatus>>;
    fn look(&mut self);
    fn stop_tree(&mut self);
    fn term(&mut self) {}
}

struct Watched<'a> {
    child: &'a mut Child,
    family: crate::Family,
}

impl Waitable for Watched<'_> {
    fn try_wait(&mut self) -> std::io::Result<Option<ExitStatus>> {
        let waited = self.child.try_wait();
        if !matches!(waited, Ok(None)) {
            self.family.root = crate::RootBirth::Gone;
        }
        waited
    }

    fn look(&mut self) {
        self.family.look(self.child.id());
    }

    fn stop_tree(&mut self) {
        #[cfg(unix)]
        self.family.end(self.child.id());
        crate::stop_tree(self.child);
    }

    fn term(&mut self) {
        crate::bounded::term_family(self.child, &mut self.family);
    }
}

fn wait_on(
    child: &mut impl Waitable,
    until: Option<Instant>,
    signals: impl Fn() -> (bool, bool),
) -> Result<WaitEnd, String> {
    let mut told = procio::ToldStop::default();
    let mut next_look = Instant::now();
    let end = loop {
        let (requested, due) = signals();
        match child.try_wait() {
            Ok(Some(status)) => break if told.sent() { WaitEnd::Stopped } else { WaitEnd::Exited(status) },
            Err(error) => {
                child.stop_tree();
                return Err(error.to_string());
            }
            Ok(None) => {}
        }
        if told.step(requested, due, || child.term()) {
            child.stop_tree();
            break WaitEnd::Stopped;
        }
        if until.is_some_and(|end| Instant::now() >= end) {
            child.stop_tree();
            break WaitEnd::Deadline;
        }
        if Instant::now() >= next_look {
            child.look();
            next_look = Instant::now() + Duration::from_millis(250);
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    crate::note_run_end();
    Ok(end)
}

pub fn wait_stoppable(child: &mut Child, until: Option<Instant>) -> Result<WaitEnd, String> {
    let mut watched = Watched {
        child,
        family: crate::Family::default(),
    };
    wait_on(&mut watched, until, || (crate::stop_requested(), crate::stop_due()))
}

#[cfg(test)]
#[path = "wait_stoppable_tests.rs"]
mod tests;
