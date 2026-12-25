use crate::WaitEnd;
use std::process::{Child, ExitStatus};
use std::time::{Duration, Instant};

pub(crate) trait Waitable {
    fn try_wait(&mut self) -> std::io::Result<Option<ExitStatus>>;
    fn look(&mut self);
    fn stop_tree(&mut self);
    fn term(&mut self) {}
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

    fn term(&mut self) {
        crate::bounded::term_family(self.child, self.family);
    }
}

pub(crate) fn wait_on(
    child: &mut impl Waitable,
    until: Option<Instant>,
    signals: impl Fn() -> (bool, bool),
    ended: impl FnOnce(bool),
) -> Result<WaitEnd, String> {
    let mut told = procio::ToldStop::default();
    let mut next_look = Instant::now();
    let (end, after_stop) = loop {
        let (requested, due) = signals();
        if let Some(end) = look_once(child, &told, &signals) {
            break end;
        }
        if told.step(requested, due, || child.term()) {
            child.stop_tree();
            break (Ok(WaitEnd::Stopped), requested);
        }
        if until.is_some_and(|end| Instant::now() >= end) {
            if let Some(end) = look_once(child, &told, &signals) {
                break end;
            }
            child.stop_tree();
            break (Ok(WaitEnd::Deadline), requested);
        }
        if Instant::now() >= next_look {
            child.look();
            next_look = Instant::now() + Duration::from_millis(250);
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    ended(after_stop);
    end
}

fn look_once(
    child: &mut impl Waitable, told: &procio::ToldStop, signals: &impl Fn() -> (bool, bool),
) -> Option<(Result<WaitEnd, String>, bool)> {
    let seen = child.try_wait();
    if matches!(seen, Ok(None)) {
        return None;
    }
    let stop_known = told.sent() || signals().0;
    match seen {
        Ok(None) => None,
        Ok(Some(_)) if stop_known => Some((Ok(WaitEnd::Stopped), true)),
        Ok(Some(status)) => Some((Ok(WaitEnd::Exited(status)), false)),
        Err(_) if stop_known => {
            child.stop_tree();
            Some((Ok(WaitEnd::Stopped), true))
        }
        Err(error) => {
            child.stop_tree();
            Some((Err(error.to_string()), false))
        }
    }
}

#[cfg(test)]
#[path = "wait_stoppable_tests.rs"]
mod tests;
