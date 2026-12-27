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
    stop_at: impl Fn() -> Option<Instant>,
    ended: impl FnOnce(bool),
) -> Result<WaitEnd, String> {
    let mut told = procio::ToldStop::default();
    let mut next_look = Instant::now();
    let passed = || until.filter(|end| Instant::now() >= *end);
    let stop_before = |end: Instant| stop_at().is_some_and(|at| at < end);
    let end_at = |end: Instant| {
        if stop_before(end) { (Ok(WaitEnd::Stopped), true) } else { (Ok(WaitEnd::Deadline), false) }
    };
    let (end, after_stop) = loop {
        let (requested, due) = signals();
        let stop_known = || passed().map_or_else(|| told.sent() || signals().0, stop_before);
        if let Some(seen) = look_once(child, stop_known) {
            break seen;
        }
        if told.step(requested, due, || child.term()) {
            let bound = passed();
            child.stop_tree();
            break bound.map_or((Ok(WaitEnd::Stopped), requested), end_at);
        }
        if let Some(end) = passed() {
            if let Some(seen) = look_once(child, || stop_before(end)) {
                break seen;
            }
            child.stop_tree();
            break end_at(end);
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
    child: &mut impl Waitable, stop_known: impl FnOnce() -> bool,
) -> Option<(Result<WaitEnd, String>, bool)> {
    let seen = child.try_wait();
    if matches!(seen, Ok(None)) {
        return None;
    }
    let stop_known = stop_known();
    match seen {
        Ok(None) => None,
        Ok(Some(_)) if stop_known => Some((Ok(WaitEnd::Stopped), true)),
        Ok(Some(status)) => Some((Ok(WaitEnd::Exited(status)), false)),
        Err(error) => {
            child.stop_tree();
            match procio::failed_wait(None, stop_known, error.to_string(), Instant::now()) {
                procio::Outcome::CouldNotFinish { reason, .. } => Some((Err(reason), false)),
                _ => Some((Ok(WaitEnd::Stopped), true)),
            }
        }
    }
}

#[cfg(test)]
#[path = "wait_stoppable_tests.rs"]
mod tests;
